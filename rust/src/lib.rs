//! Small native contracts. No search, tensors, codecs or Python dependencies.
use std::{cmp::Ordering, error::Error, fmt, hash::Hash};

/// A coherent immutable game family. Exact keys include every rule-relevant fact.
///
/// Action order has two roles: enumeration determines opening order; `Ord`
/// supplies the final deterministic tie break (Python-compatible string order
/// for the R1 string-action profile). Neither states nor actions require cloning.
///
/// ```compile_fail
/// use valanga::Game;
/// fn must_be_a_game<G: Game>() {}
/// must_be_a_game::<u32>();
/// ```
pub trait Game {
    type State;
    type Action: Ord;
    type Key: Eq + Hash;
    type Player;
    type Outcome;
    type Error;

    fn identity(&self, state: &Self::State) -> Self::Key;
    /// Replace `out` with all legal actions, without duplicates, in stable order.
    fn legal_actions(
        &self,
        state: &Self::State,
        out: &mut Vec<Self::Action>,
    ) -> Result<(), Self::Error>;
    fn transition(
        &self,
        state: &Self::State,
        action: &Self::Action,
    ) -> Result<Transition<Self::State>, Self::Error>;
    /// Authoritative status: terminal states have no actions; active states do.
    fn status(&self, state: &Self::State) -> Status<Self::Player, Self::Outcome>;
}

/// The immutable result of a transition. Optional deltas need a concrete consumer.
#[derive(Debug, PartialEq, Eq)]
pub struct Transition<S> {
    pub state: S,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status<P, O> {
    Active(P),
    Terminal(O),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Solo;

/// Finite binary64 score, with signed zero normalized for deterministic ordering.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Score(f64);

impl Score {
    pub fn new(value: f64) -> Result<Self, NonFiniteScore> {
        if !value.is_finite() {
            return Err(NonFiniteScore);
        }
        Ok(Self(if value == 0.0 { 0.0 } else { value }))
    }

    pub fn get(self) -> f64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonFiniteScore;
impl fmt::Display for NonFiniteScore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("scores must be finite")
    }
}
impl Error for NonFiniteScore {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Certainty {
    Estimate,
    Terminal,
    Forced,
}

/// Scalar/certainty summary; game outcomes remain attached to terminal states.
/// Search engines must validate the provenance of exact evidence separately.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Value {
    pub score: Score,
    pub certainty: Certainty,
}

impl Value {
    pub fn is_exact(self) -> bool {
        self.certainty != Certainty::Estimate
    }

    /// Single-agent semantics: score first, exactness on ties.
    pub fn compare_max(self, other: Self) -> Ordering {
        self.score
            .get()
            .total_cmp(&other.score.get())
            .then_with(|| self.is_exact().cmp(&other.is_exact()))
    }
}

/// Opt-in, versioned game encoding for native recovery, separate from `Game`.
///
/// The ID identifies rules, exact-key meaning and ordered action encoding. Change
/// it whenever those meanings change. Encodings must be canonical and stable;
/// decoding must reject malformed bytes. Search owns topology and value records.
pub trait StateCodec: Game {
    type DecodeError;
    fn codec_id(&self) -> &'static str;
    fn encode_state(&self, state: &Self::State) -> Vec<u8>;
    fn decode_state(&self, bytes: &[u8]) -> Result<Self::State, Self::DecodeError>;
    fn encode_identity(&self, key: &Self::Key) -> Vec<u8>;
    fn encode_action(&self, action: &Self::Action) -> Vec<u8>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finite_scores_and_exact_ties() {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Score::new(invalid).is_err());
        }
        assert_eq!(Score::new(-0.0).unwrap().get().to_bits(), 0);
        let value = |score, certainty| Value {
            score: Score::new(score).unwrap(),
            certainty,
        };
        assert_eq!(
            value(2.0, Certainty::Terminal).compare_max(value(3.0, Certainty::Estimate)),
            Ordering::Less
        );
        assert_eq!(
            value(2.0, Certainty::Forced).compare_max(value(2.0, Certainty::Estimate)),
            Ordering::Greater
        );
        assert_eq!(
            value(2.0, Certainty::Terminal).compare_max(value(2.0, Certainty::Forced)),
            Ordering::Equal
        );
    }
}
