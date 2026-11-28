#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::inconsistent_struct_constructor)]

mod gds;
mod puzzle;

pub use crate::puzzle::Puzzle;

#[cfg(test)]
mod tests {
    use crate::puzzle::{Handler, SlideTileKind};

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
    fn properly_parses_on_off_puzzles(#[values(26, 128)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::OnOff(_)));
    }

    #[rstest]
    #[case(27)]
    fn properly_parses_place_target(#[case] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::PlaceTarget(_)));
    }

    #[rstest]
    fn properly_parses_queen_puzzles(#[values(16, 17, 18, 19, 20)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Queen(_)));
    }

    #[rstest]
    #[case(12)]
    fn properly_parses_river_cross(#[case] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::RiverCross(_)));
    }

    #[rstest]
    #[case(28)]
    fn properly_parses_river_cross_2(#[case] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::RiverCross2(_)));
    }

    #[rstest]
    fn properly_parses_scale_puzzles(#[values(11, 29)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Scale(_)));
    }

    #[rstest]
    fn properly_parses_slide_puzzles(#[values(80, 92, 124, 136, 142, 143)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::SlidePuzzle(_)));
    }

    #[rstest]
    fn properly_parses_slide_puzzle_2(#[values(13, 46, 155, 159, 160, 161)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::SlidePuzzle2(_)));
    }

    #[test]
    fn attaches_slide_destinations_to_the_preceding_tile() {
        let puzzle = Puzzle::open(Path::new("./data/q92_param.gds")).unwrap();
        let Handler::SlidePuzzle(slide) = puzzle.handler else {
            panic!("Expected a Slide Puzzle");
        };

        assert_eq!(slide.tiles[0].destination_cell, Some((4, 0)));
        assert_eq!(slide.tiles[1].destination_cell, Some((4, 1)));
        assert_eq!(slide.tiles[8].destination_cell, None);
    }

    #[test]
    fn attaches_slide_goal_ids_to_the_preceding_tile() {
        let puzzle = Puzzle::open(Path::new("./data/q136_param.gds")).unwrap();
        let Handler::SlidePuzzle(slide) = puzzle.handler else {
            panic!("Expected a Slide Puzzle");
        };
        let wall = &slide.tiles[15];

        assert_eq!(slide.goals[0].cell, (6, 1));
        assert_eq!(slide.goals[0].id, 1);
        assert_eq!(slide.tiles[3].goal_id, Some(1));
        assert_eq!(wall.kind, SlideTileKind::Wall);
        assert_eq!(wall.cell, (5, 2));
        assert_eq!(wall.goal_id, Some(1));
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

    #[rstest]
    fn properly_parses_match_puzzles(#[values(1, 25, 113, 114, 117, 118, 119)] puzzle: u32) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::Match(_)));
    }

    #[test]
    fn properly_parses_match_tutorial() {
        let puzzle = Puzzle::open(Path::new("./data/q0_param.gds")).unwrap();
        assert!(matches!(puzzle.handler, Handler::MatchTutorial));
    }

    #[rstest]
    fn properly_parses_draw_input2_presets(
        #[values(
            2, 3, 5, 7, 8, 31, 33, 38, 39, 41, 45, 47, 48, 49, 52, 53, 54, 55, 57, 59, 61, 62, 64,
            66, 67, 68, 69, 70, 73, 74, 75, 76, 82, 85, 87, 90, 94, 95, 100, 103, 104, 105, 106,
            107, 108, 109, 110, 121, 122, 126, 129, 130, 133, 135, 137, 140, 144, 145, 146, 147,
            148, 149, 150, 151, 152, 153, 154, 156, 157, 158, 164, 165, 166, 167, 169, 170, 172,
            173, 175, 176, 177, 178, 179, 182, 183, 184, 185, 186, 188, 189
        )]
        puzzle: u32,
    ) {
        let puzzle = Puzzle::open(Path::new(&format!("./data/q{puzzle}_param.gds"))).unwrap();
        assert!(matches!(puzzle.handler, Handler::DrawInput2(_)));
    }
}
