use serde::Serialize;

use super::dedupe_id;
use crate::endpoints::Endpoint;

/// A withdrawal from a pot
///
/// Each value is a single withdrawal. If you don't know whether it went
/// through, for example after a timeout, send the same value again: Monzo
/// recognises it, and the money only moves once.
///
/// # Example
/// ```no_run
/// # use monzo::{Client, Withdrawal};
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let client = Client::new("ACCESS_TOKEN");
/// let withdrawal = Withdrawal::new("POT_ID", "ACCOUNT_ID", 100);
///
/// if client.withdraw_from_pot(&withdrawal).await.is_err() {
///     client.withdraw_from_pot(&withdrawal).await?;
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
#[must_use]
pub struct Withdrawal {
    endpoint: String,
    form: Form,
}

impl Withdrawal {
    /// Withdraw `amount`, in the minor units of the currency, from a pot into
    /// an account
    pub fn new(pot_id: &str, destination_account_id: &str, amount: u32) -> Self {
        Self {
            endpoint: format!("/pots/{pot_id}/withdraw"),
            form: Form {
                destination_account_id: destination_account_id.into(),
                amount,
                dedupe_id: dedupe_id(),
            },
        }
    }
}

impl Endpoint for Withdrawal {
    const METHOD: reqwest::Method = reqwest::Method::PUT;

    fn endpoint(&self) -> &str {
        &self.endpoint
    }

    fn form(&self) -> Option<&dyn erased_serde::Serialize> {
        Some(&self.form)
    }
}

#[derive(Debug, Serialize)]
struct Form {
    destination_account_id: String,
    amount: u32,
    dedupe_id: String,
}

#[cfg(test)]
mod tests {
    use super::Withdrawal;

    #[test]
    fn every_withdrawal_has_its_own_dedupe_id() {
        let first = Withdrawal::new("POT_ID", "ACCOUNT_ID", 100);
        let second = Withdrawal::new("POT_ID", "ACCOUNT_ID", 100);

        assert_ne!(first.form.dedupe_id, second.form.dedupe_id);
    }
}
