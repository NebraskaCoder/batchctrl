//! The runner's own exit code when it runs a single step from the command
//! line, so `batchctrl-runner run ... && next` behaves like the step itself.

use batchctrl_core::step::StepOutcome;

/// The process exit code that reports `outcome`, following shell conventions:
/// the step's own code when it fits in `0..=255`, `128 + signal` for a step
/// killed by a signal, and `1` for anything that does not fit.
#[must_use]
pub fn exit_code(outcome: StepOutcome) -> u8 {
    let code = match outcome {
        StepOutcome::Exited { code } => code,
        StepOutcome::Signaled { signal } => signal.saturating_add(128),
    };
    u8::try_from(code).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::exit_code;
    use batchctrl_core::step::StepOutcome;

    #[test]
    fn passes_through_codes_that_fit() {
        assert_eq!(exit_code(StepOutcome::Exited { code: 0 }), 0);
        assert_eq!(exit_code(StepOutcome::Exited { code: 3 }), 3);
        assert_eq!(exit_code(StepOutcome::Exited { code: 255 }), 255);
    }

    #[test]
    fn maps_signals_like_a_shell() {
        assert_eq!(exit_code(StepOutcome::Signaled { signal: 9 }), 137);
        assert_eq!(exit_code(StepOutcome::Signaled { signal: 15 }), 143);
    }

    #[test]
    fn codes_that_do_not_fit_become_one() {
        assert_eq!(exit_code(StepOutcome::Exited { code: -1 }), 1);
        assert_eq!(exit_code(StepOutcome::Exited { code: 256 }), 1);
        assert_eq!(exit_code(StepOutcome::Signaled { signal: 200 }), 1);
    }
}
