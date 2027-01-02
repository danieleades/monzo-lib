use serde::Serialize;

use super::dedupe_id;
use crate::endpoints::Endpoint;

/// A deposit into a pot
///
/// Each value is a single deposit. If you don't know whether it went through,
/// for example after a timeout, send the same value again: Monzo recognises it,
/// and the money only moves once.
///
/// # Example
/// ```no_run
/// # use monzo::{Client, Deposit};
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let client = Client::new("ACCESS_TOKEN");
/// let deposit = Deposit::new("POT_ID", "ACCOUNT_ID", 100);
///
/// if client.deposit_into_pot(&deposit).await.is_err() {
///     client.deposit_into_pot(&deposit).await?;
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
#[must_use]
pub struct Deposit {
    endpoint: String,
    form: Form,
}

impl Deposit {
    /// Deposit `amount`, in the minor units of the currency, from an account
    /// into a pot
    pub fn new(pot_id: &str, source_account_id: &str, amount: u32) -> Self {
        Self {
            endpoint: format!("/pots/{pot_id}/deposit"),
            form: Form {
                source_account_id: source_account_id.into(),
                amount,
                dedupe_id: dedupe_id(),
            },
        }
    }
}

impl Endpoint for Deposit {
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
    source_account_id: String,
    amount: u32,
    dedupe_id: String,
}

#[cfg(test)]
mod tests {
    use super::Deposit;

    #[test]
    fn every_deposit_has_its_own_dedupe_id() {
        let first = Deposit::new("POT_ID", "ACCOUNT_ID", 100);
        let second = Deposit::new("POT_ID", "ACCOUNT_ID", 100);

        assert_ne!(first.form.dedupe_id, second.form.dedupe_id);
    }
}
