#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

mod gds;
mod puzzle;

pub use crate::puzzle::Puzzle;

#[cfg(test)]
mod tests {
    use crate::puzzle::Handler;

    use super::*;
    use rstest::rstest;
    use std::path::Path;

    #[rstest]
    fn properly_parses_button_puzzles(
        #[values(
            23, 30, 32, 35, 36, 40, 50, 51, 58, 65, 72, 102, 123, 168, 171, 174, 180, 181, 187
        )]
        puzzle: u32,
    ) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::FreeButton(_)));
    }

    #[rstest]
    #[case(9)]
    fn properly_parses_coin_puzzles(#[case] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Coin(_)));
    }

    #[rstest]
    #[case(10)]
    fn properly_parses_connect_puzzles(#[case] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Connect(_)));
    }

    #[rstest]
    fn properly_parses_cup_puzzles(#[values(14, 15, 141)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Cup(_)));
    }

    #[rstest]
    fn properly_parses_cut_puzzles(
        #[values(6, 77, 78, 79, 81, 84, 86, 88, 97, 101, 120)] puzzle: u32,
    ) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Cut(_)));
    }

    #[rstest]
    fn properly_parses_drag_puzzles(#[values(71, 111, 127, 132, 162)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Drag(_)));
    }
}
