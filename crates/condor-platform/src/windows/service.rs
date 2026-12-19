//! Running under the Windows Service Control Manager.

use std::ffi::OsString;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{
    self, ServiceControlHandlerResult, ServiceStatusHandle,
};
use windows_service::{define_windows_service, service_dispatcher};

use crate::{PlatformError, Signal};

type Body = fn(Sender<Signal>, Receiver<Signal>);

/// Longer than giving every adapter its DNS back takes.
const STOPPING_WITHIN: Duration = Duration::from_secs(30);

/// The system calls `main_of_service` with no context: this is how it finds what to run.
static SERVICE: OnceLock<(&str, Body)> = OnceLock::new();

/// Runs `body` as the service `name` and returns when it stops.
pub fn host(name: &'static str, body: Body) -> Result<(), PlatformError> {
    SERVICE.set((name, body)).map_err(|_| PlatformError::Host)?;
    service_dispatcher::start(name, ffi_main).map_err(|_| PlatformError::Host)
}

define_windows_service!(ffi_main, main_of_service);

fn main_of_service(_: Vec<OsString>) {
    // A failure here shows in the system's service log as a service that did not start.
    let _failed = run();
}

fn run() -> windows_service::Result<()> {
    let Some(&(name, body)) = SERVICE.get() else {
        return Ok(());
    };
    let (signals, received) = channel();
    let stop = signals.clone();
    // The handler exists before the handle it reports through.
    let reporter = Arc::new(OnceLock::<ServiceStatusHandle>::new());
    let stopping = reporter.clone();
    let status = service_control_handler::register(name, move |control| match control {
        // Shutdown counts too: the computer starts again with its own DNS.
        ServiceControl::Stop | ServiceControl::Shutdown => {
            // Restoring takes a moment, and a service still "running" looks like it refused.
            if let Some(&status) = stopping.get() {
                let _unheard = report(status, ServiceState::StopPending);
            }
            let _stopped = stop.send(Signal::Stop);
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    })?;
    let _already_set = reporter.set(status);

    report(status, ServiceState::Running)?;
    body(signals, received);
    report(status, ServiceState::Stopped)
}

fn report(status: ServiceStatusHandle, state: ServiceState) -> windows_service::Result<()> {
    let accepts = if state == ServiceState::Running {
        ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN
    } else {
        ServiceControlAccept::empty()
    };
    status.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: state,
        controls_accepted: accepts,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: if state == ServiceState::StopPending {
            STOPPING_WITHIN
        } else {
            Duration::default()
        },
        process_id: None,
    })
}
