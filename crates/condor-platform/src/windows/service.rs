//! Running under the Windows Service Control Manager.

use std::ffi::OsString;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};

use crate::{PlatformError, Signal};

type Body = fn(Sender<Signal>, Receiver<Signal>);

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
    let status = service_control_handler::register(name, move |control| match control {
        // Shutdown counts too: the computer starts again with its own DNS.
        ServiceControl::Stop | ServiceControl::Shutdown => {
            let _stopped = stop.send(Signal::Stop);
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    })?;

    let report = |state, accepts| {
        status.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: accepts,
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        })
    };
    report(
        ServiceState::Running,
        ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
    )?;
    body(signals, received);
    report(ServiceState::Stopped, ServiceControlAccept::empty())
}
