pub mod client;
pub mod types;
pub mod network;
pub mod error;
pub mod stream;

pub use client::{MevShareClient, MevShareClientBuilder};
pub use network::MevShareNetworks;
pub use types::*;
pub use error::MevShareError;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}