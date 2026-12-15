use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use condor_dns::{DnsError, Query};

const TYPE_AAAA: u16 = 28;
/// Short, so a domain that wins an appeal works again within a minute.
const BLOCKED_TTL_SECONDS: u32 = 60;
/// Firefox turns its automatic DoH off when this name does not exist (DE-6).
const DOH_CANARY: &str = "use-application-dns.net";

/// Where a blocked name is sent: the local block page.
#[derive(Debug, Clone, Copy)]
pub struct BlockPage {
    pub v4: Ipv4Addr,
    pub v6: Ipv6Addr,
}

impl Default for BlockPage {
    fn default() -> Self {
        Self {
            v4: Ipv4Addr::LOCALHOST,
            v6: Ipv6Addr::LOCALHOST,
        }
    }
}

impl BlockPage {
    /// For when there is no page: an address nothing answers on, so a blocked site never shows
    /// whatever else listens on this computer.
    pub const NOWHERE: Self = Self {
        v4: Ipv4Addr::UNSPECIFIED,
        v6: Ipv6Addr::UNSPECIFIED,
    };
}

pub(crate) fn is_doh_canary(name: &str) -> bool {
    name.eq_ignore_ascii_case(DOH_CANARY)
}

/// Writes the answer for a blocked name. Types other than A and AAAA get an empty answer, so
/// none of them leads past the block page.
pub(crate) fn blocked(
    query: &Query<'_>,
    page: BlockPage,
    out: &mut [u8],
) -> Result<usize, DnsError> {
    let address = match query.qtype() {
        TYPE_AAAA => IpAddr::V6(page.v6),
        _ => IpAddr::V4(page.v4),
    };
    query.write_address(address, BLOCKED_TTL_SECONDS, out)
}
