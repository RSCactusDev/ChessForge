//! Text codes for domain enums in the database: the same camelCase names the
//! frontend sees. Each mapping is an exhaustive `match`, so a new variant can't be
//! forgotten.

use chessforge_domain::{
    AbsenceKind, ByePoints, Color, DoubleRoundRobinOrder, FirstColor, GameResult, PairingSystem,
    RoundStatus, Sex, Tiebreak, TimeControl, Title, TournamentStatus, WithdrawalTreatment,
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
    TimeControl::Checkers => "checkers",
});

codes!(pairing_system_code, pairing_system_from_code, PairingSystem {
    PairingSystem::SingleRoundRobin => "singleRoundRobin",
    PairingSystem::DoubleRoundRobin => "doubleRoundRobin",
    PairingSystem::SwissDutch => "swissDutch",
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
    Tiebreak::Buchholz => "buchholz",
    Tiebreak::BuchholzCut1 => "buchholzCut1",
});

codes!(result_code, result_from_code, GameResult {
    GameResult::WhiteWin => "whiteWin",
    GameResult::Draw => "draw",
    GameResult::BlackWin => "blackWin",
    GameResult::WhiteForfeitWin => "whiteForfeitWin",
    GameResult::BlackForfeitWin => "blackForfeitWin",
    GameResult::DoubleForfeit => "doubleForfeit",
});

codes!(round_status_code, round_status_from_code, RoundStatus {
    RoundStatus::Pending => "pending",
    RoundStatus::Published => "published",
    RoundStatus::Closed => "closed",
});

codes!(treatment_code, treatment_from_code, WithdrawalTreatment {
    WithdrawalTreatment::Annul => "annul",
    WithdrawalTreatment::ForfeitRemaining => "forfeitRemaining",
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
            TimeControl::Checkers,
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
        for r in GameResult::ALL {
            assert_eq!(result_code(r), serde_name(r));
            assert_eq!(result_from_code(result_code(r)), Some(r));
        }
        for r in [
            RoundStatus::Pending,
            RoundStatus::Published,
            RoundStatus::Closed,
        ] {
            assert_eq!(round_status_code(r), serde_name(r));
        }
        for w in [
            WithdrawalTreatment::Annul,
            WithdrawalTreatment::ForfeitRemaining,
        ] {
            assert_eq!(treatment_code(w), serde_name(w));
        }
        assert_eq!(sex_code(Sex::Female), serde_name(Sex::Female));
        assert_eq!(title_code(Title::WGM), serde_name(Title::WGM));
        assert_eq!(time_control_from_code("classic"), None);
    }
}

codes!(absence_kind_code, absence_kind_from_code, AbsenceKind {
    AbsenceKind::HalfPointBye => "halfPointBye",
    AbsenceKind::ZeroPointBye => "zeroPointBye",
});

codes!(first_color_setting_code, first_color_setting_from_code, FirstColor {
    FirstColor::Lot => "lot",
    FirstColor::White => "white",
    FirstColor::Black => "black",
});

codes!(color_code, color_from_code, Color {
    Color::White => "white",
    Color::Black => "black",
});
