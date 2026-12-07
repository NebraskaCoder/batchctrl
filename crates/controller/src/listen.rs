//! Where the controller listens for runners.
//!
//! Until the runner link has TLS (Block 15 in `docs/roadmap.md`), the runner
//! token and dispatched commands travel in plaintext, so the controller only
//! listens on a loopback address: reachable from the same machine, never from
//! the network.

use std::net::SocketAddr;

/// The address the controller listens on when none is given.
pub const DEFAULT_LISTEN: &str = "127.0.0.1:7420";

/// Why a listen address was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ListenError {
    /// The address is reachable from other machines.
    #[error(
        "refusing to listen on {0}: only loopback addresses (such as 127.0.0.1 \
         or [::1]) are allowed until the runner link has TLS"
    )]
    NotLoopback(SocketAddr),
}

/// Returns `addr` if the controller may listen on it: a loopback address.
///
/// # Errors
///
/// [`ListenError::NotLoopback`] for any other address, including the
/// unspecified addresses `0.0.0.0` and `[::]`, which listen on every
/// interface.
pub fn check_listen_addr(addr: SocketAddr) -> Result<SocketAddr, ListenError> {
    if addr.ip().is_loopback() {
        Ok(addr)
    } else {
        Err(ListenError::NotLoopback(addr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(addr: &str) -> Result<SocketAddr, ListenError> {
        check_listen_addr(addr.parse().unwrap())
    }

    #[test]
    fn the_default_is_allowed() {
        assert!(check(DEFAULT_LISTEN).is_ok());
    }

    #[test]
    fn loopback_addresses_are_allowed() {
        for addr in ["127.0.0.1:0", "127.1.2.3:7420", "[::1]:7420"] {
            assert!(check(addr).is_ok(), "{addr}");
        }
    }

    #[test]
    fn other_addresses_are_refused() {
        for addr in [
            "0.0.0.0:7420",
            "[::]:7420",
            "192.168.1.10:7420",
            "[2001:db8::1]:7420",
        ] {
            assert!(
                matches!(check(addr), Err(ListenError::NotLoopback(_))),
                "{addr}"
            );
        }
    }

    #[test]
    fn the_error_explains_why() {
        let message = check("0.0.0.0:7420").unwrap_err().to_string();
        assert!(message.contains("0.0.0.0:7420"), "{message}");
        assert!(message.contains("TLS"), "{message}");
    }
}
