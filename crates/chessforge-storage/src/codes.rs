//! Text codes for domain enums in the database: the same camelCase names the
//! frontend sees. Each mapping is an exhaustive `match`, so a new variant can't be
//! forgotten.

use chessforge_domain::{
    ByePoints, DoubleRoundRobinOrder, PairingSystem, Sex, Tiebreak, TimeControl, Title,
    TournamentStatus,
};

macro_rules! codes {
    ($to:ident, $from:ident, $ty:ty { $($variant:path => $code:literal),+ $(,)? }) => {
        pub(crate) fn $to(value: $ty) -> &'static str {
            match value {
                $($variant => $code),+
            }
        }
        pub(crate) fn $from(code: &str) -> Option<$ty> {
            match code {
                $($code => Some($variant),)+
                _ => None,
            }
        }
    };
}

codes!(title_code, title_from_code, Title {
    Title::GM => "GM",
    Title::IM => "IM",
    Title::FM => "FM",
    Title::CM => "CM",
    Title::WGM => "WGM",
    Title::WIM => "WIM",
    Title::WFM => "WFM",
    Title::WCM => "WCM",
});

codes!(sex_code, sex_from_code, Sex {
    Sex::Male => "male",
    Sex::Female => "female",
});

codes!(time_control_code, time_control_from_code, TimeControl {
    TimeControl::Standard => "standard",
    TimeControl::Rapid => "rapid",
    TimeControl::Blitz => "blitz",
});

codes!(pairing_system_code, pairing_system_from_code, PairingSystem {
    PairingSystem::SingleRoundRobin => "singleRoundRobin",
    PairingSystem::DoubleRoundRobin => "doubleRoundRobin",
});

codes!(order_code, order_from_code, DoubleRoundRobinOrder {
    DoubleRoundRobinOrder::FideRecommended => "fideRecommended",
    DoubleRoundRobinOrder::PlainBerger => "plainBerger",
});

codes!(bye_points_code, bye_points_from_code, ByePoints {
    ByePoints::Zero => "zero",
    ByePoints::Half => "half",
    ByePoints::One => "one",
});

codes!(status_code, status_from_code, TournamentStatus {
    TournamentStatus::Draft => "draft",
    TournamentStatus::Started => "started",
    TournamentStatus::Finished => "finished",
});

codes!(tiebreak_code, tiebreak_from_code, Tiebreak {
    Tiebreak::DirectEncounter => "directEncounter",
    Tiebreak::SonnebornBerger => "sonnebornBerger",
    Tiebreak::Wins => "wins",
    Tiebreak::GamesWon => "gamesWon",
    Tiebreak::Koya => "koya",
});

#[cfg(test)]
mod tests {
    use super::*;

    /// The database codes must be the names the frontend sees (serde camelCase).
    #[test]
    fn codes_match_serde_names() {
        fn serde_name<T: serde::Serialize>(value: T) -> String {
            serde_json::to_value(value)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        }
        for t in [
            TimeControl::Standard,
            TimeControl::Rapid,
            TimeControl::Blitz,
        ] {
            assert_eq!(time_control_code(t), serde_name(t));
            assert_eq!(time_control_from_code(time_control_code(t)), Some(t));
        }
        for t in [
            Tiebreak::DirectEncounter,
            Tiebreak::SonnebornBerger,
            Tiebreak::Wins,
            Tiebreak::GamesWon,
            Tiebreak::Koya,
        ] {
            assert_eq!(tiebreak_code(t), serde_name(t));
            assert_eq!(tiebreak_from_code(tiebreak_code(t)), Some(t));
        }
        for b in [ByePoints::Zero, ByePoints::Half, ByePoints::One] {
            assert_eq!(bye_points_code(b), serde_name(b));
        }
        for s in [
            TournamentStatus::Draft,
            TournamentStatus::Started,
            TournamentStatus::Finished,
        ] {
            assert_eq!(status_code(s), serde_name(s));
        }
        for p in [
            PairingSystem::SingleRoundRobin,
            PairingSystem::DoubleRoundRobin,
        ] {
            assert_eq!(pairing_system_code(p), serde_name(p));
        }
        for o in [
            DoubleRoundRobinOrder::FideRecommended,
            DoubleRoundRobinOrder::PlainBerger,
        ] {
            assert_eq!(order_code(o), serde_name(o));
        }
        assert_eq!(sex_code(Sex::Female), serde_name(Sex::Female));
        assert_eq!(title_code(Title::WGM), serde_name(Title::WGM));
        assert_eq!(time_control_from_code("classic"), None);
    }
}
