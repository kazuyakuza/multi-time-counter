use crate::domain::domain_error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HourlyRate {
    amount: f64,
}

impl HourlyRate {
    pub fn new(amount: f64) -> Result<HourlyRate, DomainError> {
        if is_valid_amount(amount) {
            Ok(HourlyRate { amount })
        } else {
            Err(DomainError::InvalidHourlyRate)
        }
    }

    pub fn amount(self) -> f64 {
        self.amount
    }
}

fn is_valid_amount(amount: f64) -> bool {
    amount.is_finite() && amount >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_amount_is_rejected() {
        assert!(HourlyRate::new(-1.0).is_err());
    }

    #[test]
    fn nan_amount_is_rejected() {
        assert!(HourlyRate::new(f64::NAN).is_err());
    }

    #[test]
    fn zero_amount_is_valid() {
        assert!(HourlyRate::new(0.0).is_ok());
    }

    #[test]
    fn valid_amount_is_stored() {
        assert_eq!(HourlyRate::new(25.5).unwrap().amount(), 25.5);
    }
}
