use std::{collections::HashMap, io, str::FromStr};

use crate::gds::{GdsReader, Opcode};

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Puzzle {
    pub handler: Handler,
    pub hints: Option<u32>,
    pub judge: Option<Character>,
    pub puzzle_art: Option<PuzzleArt>,
    pub correct_answer_art: Option<CorrectAnswerArt>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Character {
    Luke,
    Layton,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "type", content = "data", rename_all = "lowercase")
)]
pub enum Handler {
    MatchTutorial,
    Cup(CupPuzzle),
    Cut(CutPuzzle),
    Coin(CoinPuzzle),
    Drag(DragPuzzle),
    Tile(TilePuzzle),
    Trace(TracePuzzle),
    Match(MatchPuzzle),
    Scale(ScalePuzzle),
    Queen(QueenPuzzle),
    Connect(ConnectPuzzle),
    OnOff(Vec<OnOffSwitch>),
    SlidePuzzle(SlidePuzzle),
    SlidePuzzle2(SlidePuzzle),
    RiverCross(RiverCrossPuzzle),
    DrawInput2(DrawInput2Puzzle),
    FreeButton(Vec<AnswerButton>),
    TraceButton(TraceButtonPuzzle),
    RiverCross2(RiverCross2Puzzle),
    PlaceTarget(Vec<PlaceTargetMarker>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HandlerKind {
    Cut,
    Cup,
    Coin,
    Tile,
    Drag,
    Match,
    Queen,
    Scale,
    OnOff,
    Trace,
    Connect,
    FreeButton,
    DrawInput2,
    RiverCross,
    PlaceTarget,
    SlidePuzzle,
    RiverCross2,
    TraceButton,
    SlidePuzzle2,
    MatchTutorial,
}

impl FromStr for HandlerKind {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Cup" => Ok(Self::Cup),
            "Coin" => Ok(Self::Coin),
            "Tile" => Ok(Self::Tile),
            "Trace" => Ok(Self::Trace),
            "Match" => Ok(Self::Match),
            "Queen" => Ok(Self::Queen),
            "Scale" => Ok(Self::Scale),
            "On Off" => Ok(Self::OnOff),
            "Cut Puzzle" => Ok(Self::Cut),
            "Connect" => Ok(Self::Connect),
            "Drag Puzzle" => Ok(Self::Drag),
            "Free Button" => Ok(Self::FreeButton),
            "Draw Input2" => Ok(Self::DrawInput2),
            "River Cross" => Ok(Self::RiverCross),
            "Place Target" => Ok(Self::PlaceTarget),
            "Slide Puzzle" => Ok(Self::SlidePuzzle),
            "Trace Button" => Ok(Self::TraceButton),
            "River Cross 2" => Ok(Self::RiverCross2),
            "Slide Puzzle 2" => Ok(Self::SlidePuzzle2),
            "Match Tutorial" => Ok(Self::MatchTutorial),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PuzzleArt {
    pub asset: String,
    pub background_layer: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CorrectAnswerArt {
    pub puzzle_id: u32,
    pub is_localized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AnswerButton {
    pub x: u32,
    pub y: u32,
    pub sprite: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OnOffSwitch {
    pub x: u32,
    pub y: u32,
    pub sprite: String,
    pub required_on: bool,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlaceTargetMarker {
    pub sprite: String,
    pub distance_tolerance: f32,
    pub answer_point: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QueenPuzzle {
    pub rule: QueenRule,
    pub queens_to_place: u32,
    pub board_origin: (u32, u32),
    pub board_size_in_cells: u32,
    pub fixed_queens: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum QueenRule {
    /// Each queen must be safe. Each empty square must be under attack.
    CoverBoard,
    NonAttacking,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RiverCrossPuzzle {
    pub wolf_positions: Vec<(u32, u32)>,
    pub chick_positions: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RiverCross2Puzzle {
    pub wolf_positions: Vec<(u32, u32)>,
    pub sheep_positions: Vec<(u32, u32)>,
    pub captain_positions: Vec<(u32, u32)>,
    pub cabbage_positions: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScalePuzzle {
    pub weight_count: u32,
    pub weighing_limit: Option<u32>,
    pub odd_weight_rule: OddWeightRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OddWeightRule {
    Lighter,
    Heavier,
    LighterOrHeavier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SlidePuzzle {
    pub cell_size: u32,
    pub goals: Vec<SlideGoal>,
    pub tiles: Vec<SlideTile>,
    pub rule_mode: Option<u32>,
    pub grid_origin: (u32, u32),
    pub size_in_cells: (u32, u32),
    pub use_live_board_for_question_intro: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SlideTile {
    pub cell: (u32, u32),
    pub animation: String,
    pub kind: SlideTileKind,
    pub goal_id: Option<u32>,
    pub destination_cell: Option<(u32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum SlideTileKind {
    Exit,
    Wall,
    Movable,
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SlideGoal {
    pub id: u32,
    pub cell: (u32, u32),
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TilePuzzle {
    pub retry_enabled: bool,
    pub pieces: Vec<TilePiece>,
    pub rule_mode: Option<u32>,
    pub answer_layout_count: u32,
    pub target_slots: Vec<(u32, u32)>,
    /// Required angles in piece order.
    pub answer_rotations_degrees: Vec<f32>,
    pub use_live_board_for_question_intro: bool,
    pub rotation_regions: Vec<TileRotationRegion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TilePiece {
    pub variant: u32,
    pub sprite: String,
    pub start: (u32, u32),
    /// The destination at each index applies to the layout at that index.
    pub answer_destinations: Vec<TileDestination>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TileDestination {
    PieceStart(usize),
    TargetSlot(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TileRotationRegion {
    pub size: (u32, u32),
    pub origin: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TracePuzzle {
    pub fill_seed: (u32, u32),
    pub inside_points: Vec<(u32, u32)>,
    pub outside_points: Vec<(u32, u32)>,
    pub ink_color: Option<(u32, u32, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TraceButtonPuzzle {
    pub ink_color: Option<(u32, u32, u32)>,
    pub candidates: Vec<TraceButtonCandidate>,
    pub bounds_corners: Option<[(u32, u32); 2]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TraceButtonCandidate {
    pub is_correct: bool,
    pub center: (u32, u32),
    pub size_parameter: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoinPuzzle {
    pub moves: u32,
    pub answer_positions: Vec<(u32, u32)>,
    pub initial_positions: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConnectPuzzle {
    pub pairs: Vec<ConnectPair>,
    pub grid_origin: (u32, u32),
    pub blocked_rectangles: Vec<[u32; 4]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConnectPair {
    pub id: u32,
    pub endpoint_cells: [(u32, u32); 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CupPuzzle {
    pub pitchers: Vec<Pitcher>,
    pub liquid_color: Option<(u32, u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CutPuzzle {
    pub rule_mode: u32,
    pub masks: Vec<CutMask>,
    pub board_size: (u32, u32),
    pub move_limit: Option<u32>,
    pub board_origin: (u32, u32),
    pub snap_points: Vec<(u32, u32)>,
    pub board_parameter: Option<u32>,
    pub coordinate_scale: Option<u32>,
    pub allow_diagonal_segments: bool,
    pub ink_color: Option<(u32, u32, u32)>,
    pub answer_segments: Vec<[(u32, u32); 2]>,
    pub use_live_board_for_question_intro: bool,
    pub first_line_color: Option<(u32, u32, u32)>,
    pub second_line_color: Option<(u32, u32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CutMask {
    pub code: u32,
    pub to: (u32, u32),
    pub from: (u32, u32),
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DragPuzzle {
    pub pieces: Vec<DragPiece>,
    pub answer_points: Vec<(u32, u32)>,
    pub distance_tolerance: Option<f32>,
    pub ink_color: Option<(u32, u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DragPiece {
    pub sprite: String,
    pub start: (u32, u32),
    pub animation: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawInput2Puzzle {
    pub fields: Vec<DrawField>,
    pub character_mode: DrawCharacterMode,
    pub ink_color: Option<(u32, u32, u32)>,
    pub use_live_board_for_question_intro: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawCharacterMode {
    Digits,
    Katakana,
    Hiragana,
    LatinLetters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawFieldPosition {
    Preset(i32),
    Coordinates { x: i32, y: i32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawField {
    pub answer: String,
    pub max_characters: u32,
    pub position: DrawFieldPosition,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchPuzzle {
    pub move_limit: u32,
    pub target_matches: Vec<MatchTarget>,
    pub initial_matches: Vec<MatchPlacement>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchPlacement {
    pub angle_degrees: f32,
    pub position: (u32, u32),
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchTarget {
    pub placement: MatchPlacement,
    pub tolerance: Option<MatchTolerance>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchTolerance {
    pub distance: f32,
    pub angle_degrees: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Pitcher {
    pub variant: u32,
    pub sprite: String,
    pub position: (u32, u32),
    pub target_tenths_of_liter: u32,
    pub capacity_tenths_of_liter: u32,
}

impl Puzzle {
    /// Reads a GDS file from the specified path and parses it into a Puzzle instance.
    ///
    /// # Errors
    ///
    /// Returns an `io::Error` if the file cannot be read or parsed.
    pub fn open(path: &std::path::Path) -> io::Result<Self> {
        let mut reader = GdsReader::open(path)?;

        let mut hints = None;
        let mut judge = None;
        let mut name = None;
        let mut commands = Vec::new();
        let mut puzzle_art = None;
        let mut correct_answer_art = None;

        while let Some(opcode) = reader.next_opcode()? {
            match opcode {
                Opcode::Handler(handler) => {
                    name = Some(handler);
                }
                Opcode::Judge(character) => {
                    judge = Some(character);
                }
                Opcode::Hints(count) => {
                    hints = Some(count);
                }
                Opcode::PuzzleArt(art) => {
                    puzzle_art = Some(art);
                }
                Opcode::CorrectAnswerArt(art) => {
                    correct_answer_art = Some(art);
                }
                _ => commands.push(opcode),
            }
        }

        let handler = match name {
            Some(HandlerKind::MatchTutorial) => Handler::MatchTutorial,
            Some(HandlerKind::Cup) => Handler::Cup(parse_cup(commands)?),
            Some(HandlerKind::Cut) => Handler::Cut(parse_cut(commands)?),
            Some(HandlerKind::Coin) => Handler::Coin(parse_coin(commands)?),
            Some(HandlerKind::Drag) => Handler::Drag(parse_drag(commands)?),
            Some(HandlerKind::Tile) => Handler::Tile(parse_tile(commands)?),
            Some(HandlerKind::Trace) => Handler::Trace(parse_trace(commands)?),
            Some(HandlerKind::Match) => Handler::Match(parse_match(commands)?),
            Some(HandlerKind::Queen) => Handler::Queen(parse_queen(commands)?),
            Some(HandlerKind::Scale) => Handler::Scale(parse_scale(commands)?),
            Some(HandlerKind::OnOff) => Handler::OnOff(parse_on_off(commands)),
            Some(HandlerKind::Connect) => Handler::Connect(parse_connect(commands)?),
            Some(HandlerKind::RiverCross) => Handler::RiverCross(parse_river_cross(commands)),
            Some(HandlerKind::DrawInput2) => Handler::DrawInput2(parse_draw_input2(&commands)?),
            Some(HandlerKind::PlaceTarget) => Handler::PlaceTarget(parse_place_target(commands)),
            Some(HandlerKind::TraceButton) => Handler::TraceButton(parse_trace_button(commands)),
            Some(HandlerKind::SlidePuzzle) => Handler::SlidePuzzle(parse_slide_puzzle(commands)?),
            Some(HandlerKind::RiverCross2) => Handler::RiverCross2(parse_river_cross_2(commands)),
            Some(HandlerKind::SlidePuzzle2) => Handler::SlidePuzzle2(parse_slide_puzzle(commands)?),
            Some(HandlerKind::FreeButton) => {
                Handler::FreeButton(answer_buttons(commands).collect())
            }
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Missing handler",
                ));
            }
        };

        Ok(Self {
            hints,
            judge,
            handler,
            puzzle_art,
            correct_answer_art,
        })
    }
}

fn answer_buttons(commands: Vec<Opcode>) -> impl Iterator<Item = AnswerButton> {
    commands.into_iter().filter_map(|opcode| match opcode {
        Opcode::AnswerButton(button) => Some(button),
        _ => None,
    })
}

fn parse_on_off(commands: Vec<Opcode>) -> Vec<OnOffSwitch> {
    answer_buttons(commands)
        .map(|button| OnOffSwitch {
            x: button.x,
            y: button.y,
            sprite: button.sprite,
            required_on: button.is_correct,
        })
        .collect()
}

fn parse_place_target(commands: Vec<Opcode>) -> Vec<PlaceTargetMarker> {
    commands
        .into_iter()
        .filter_map(|opcode| match opcode {
            Opcode::PlaceTargetMarker(marker) => Some(marker),
            _ => None,
        })
        .collect()
}

fn parse_river_cross(commands: Vec<Opcode>) -> RiverCrossPuzzle {
    let mut river = RiverCrossPuzzle {
        wolf_positions: Vec::new(),
        chick_positions: Vec::new(),
    };

    for opcode in commands {
        match opcode {
            Opcode::RiverWolfPosition(position) => river.wolf_positions.push(position),
            Opcode::RiverChickPosition(position) => river.chick_positions.push(position),
            _ => {}
        }
    }

    river
}

fn parse_river_cross_2(commands: Vec<Opcode>) -> RiverCross2Puzzle {
    let mut river = RiverCross2Puzzle {
        wolf_positions: Vec::new(),
        sheep_positions: Vec::new(),
        cabbage_positions: Vec::new(),
        captain_positions: Vec::new(),
    };

    for opcode in commands {
        match opcode {
            Opcode::RiverWolfPosition(position) => river.wolf_positions.push(position),
            Opcode::RiverSheepPosition(position) => river.sheep_positions.push(position),
            Opcode::RiverCabbagePosition(position) => river.cabbage_positions.push(position),
            Opcode::RiverCaptainPosition(position) => river.captain_positions.push(position),
            _ => {}
        }
    }

    river
}

fn parse_scale(commands: Vec<Opcode>) -> io::Result<ScalePuzzle> {
    let mut weight_count = None;
    let mut weighing_limit = None;
    let mut odd_weight_rule = None;

    for opcode in commands {
        match opcode {
            Opcode::MoveLimit(limit) => weighing_limit = Some(limit),
            Opcode::ScaleWeightCount(count) => weight_count = Some(count),
            Opcode::ScaleOddWeightRule(rule) => odd_weight_rule = Some(rule),
            _ => {}
        }
    }

    let (Some(weight_count), Some(odd_weight_rule)) = (weight_count, odd_weight_rule) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "A Scale puzzle requires a weight count and an odd weight rule",
        ));
    };

    Ok(ScalePuzzle {
        weight_count,
        weighing_limit,
        odd_weight_rule,
    })
}

fn parse_slide_puzzle(commands: Vec<Opcode>) -> io::Result<SlidePuzzle> {
    let mut cell_size = None;
    let mut rule_mode = None;
    let mut goals = Vec::new();
    let mut grid_origin = None;
    let mut size_in_cells = None;
    let mut tiles = Vec::<SlideTile>::new();
    let mut use_live_board_for_question_intro = false;

    for opcode in commands {
        match opcode {
            Opcode::RuleMode(mode) => rule_mode = Some(mode),
            Opcode::SlideTile(tile) => tiles.push(tile),
            Opcode::SlideGoal(goal) => goals.push(goal),
            Opcode::CoordinateScale(size) => cell_size = Some(size),
            Opcode::GridOrigin { x, y } => grid_origin = Some((x, y)),
            Opcode::UseLiveBoardForQuestionIntro => use_live_board_for_question_intro = true,
            Opcode::BoardSize { width, height } => size_in_cells = Some((width, height)),
            Opcode::AnswerPoint(cell) => {
                if let Some(tile) = tiles.last_mut() {
                    tile.destination_cell = Some(cell);
                }
            }
            Opcode::SlideTileGoalId(id) => {
                if let Some(tile) = tiles.last_mut() {
                    tile.goal_id = Some(id);
                }
            }
            _ => {}
        }
    }

    let (Some(grid_origin), Some(size_in_cells), Some(cell_size)) =
        (grid_origin, size_in_cells, cell_size)
    else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "A Slide Puzzle requires a grid origin, grid dimensions, and a cell size",
        ));
    };

    Ok(SlidePuzzle {
        tiles,
        goals,
        cell_size,
        rule_mode,
        grid_origin,
        size_in_cells,
        use_live_board_for_question_intro,
    })
}

fn parse_tile(commands: Vec<Opcode>) -> io::Result<TilePuzzle> {
    let answer_layout_count = commands
        .iter()
        .rev()
        .find_map(|opcode| match opcode {
            Opcode::TileAnswerLayoutCount(count) => Some(*count),
            _ => None,
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Missing Tile answer layout count",
            )
        })?;

    let mut answers = Vec::new();
    let mut board_slots = Vec::new();
    let mut tile = TilePuzzle {
        rule_mode: None,
        pieces: Vec::new(),
        retry_enabled: true,
        answer_layout_count,
        target_slots: Vec::new(),
        rotation_regions: Vec::new(),
        answer_rotations_degrees: Vec::new(),
        use_live_board_for_question_intro: false,
    };

    for opcode in commands {
        match opcode {
            Opcode::DisableRetry => tile.retry_enabled = false,
            Opcode::RuleMode(mode) => tile.rule_mode = Some(mode),
            Opcode::TileAnswer { piece, slot } => answers.push((piece, slot)),
            Opcode::TileAnswerRotation(angle) => tile.answer_rotations_degrees.push(angle),
            Opcode::UseLiveBoardForQuestionIntro => tile.use_live_board_for_question_intro = true,
            Opcode::TileRotationRegion(region) => tile.rotation_regions.push(region),
            Opcode::TilePiece(piece) => {
                board_slots.push(TileDestination::PieceStart(tile.pieces.len()));
                tile.pieces.push(piece);
            }
            Opcode::TileTargetSlot(slot) => {
                board_slots.push(TileDestination::TargetSlot(tile.target_slots.len()));
                tile.target_slots.push(slot);
            }
            _ => {}
        }
    }

    for (index, slot) in answers {
        let piece = tile.pieces.get_mut(index as usize).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unknown Tile piece {index}"),
            )
        })?;

        let destination = if slot < 0 {
            // A negative value stores the complement of the board slot index.
            *board_slots
                .get((!slot).cast_unsigned() as usize)
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Unknown Tile board slot {slot}"),
                    )
                })?
        } else {
            TileDestination::TargetSlot(slot.cast_unsigned() as usize)
        };

        piece.answer_destinations.push(destination);
    }

    Ok(tile)
}

fn parse_trace(commands: Vec<Opcode>) -> io::Result<TracePuzzle> {
    let mut fill_seed = None;
    let mut ink_color = None;
    let mut inside_points = Vec::new();
    let mut outside_points = Vec::new();

    for opcode in commands {
        match opcode {
            Opcode::InkColor(color) => ink_color = Some(color),
            Opcode::TraceFillSeed(point) => fill_seed = Some(point),
            Opcode::TraceInsidePoint(point) => inside_points.push(point),
            Opcode::TraceOutsidePoint(point) => outside_points.push(point),
            _ => {}
        }
    }

    let fill_seed = fill_seed
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Missing Trace fill seed"))?;

    Ok(TracePuzzle {
        ink_color,
        fill_seed,
        inside_points,
        outside_points,
    })
}

fn parse_trace_button(commands: Vec<Opcode>) -> TraceButtonPuzzle {
    let mut trace = TraceButtonPuzzle {
        ink_color: None,
        bounds_corners: None,
        candidates: Vec::new(),
    };

    for opcode in commands {
        match opcode {
            Opcode::InkColor(color) => trace.ink_color = Some(color),
            Opcode::TraceBounds(corners) => trace.bounds_corners = Some(corners),
            Opcode::TraceButtonCandidate(candidate) => trace.candidates.push(candidate),
            _ => {}
        }
    }

    trace
}

fn parse_queen(commands: Vec<Opcode>) -> io::Result<QueenPuzzle> {
    let mut rule = None;
    let mut queens_to_place = None;
    let mut board = None;
    let mut fixed_queens = Vec::new();

    for opcode in commands {
        match opcode {
            Opcode::QueenRule(value) => rule = Some(value),
            Opcode::FixedQueen(cell) => fixed_queens.push(cell),
            Opcode::QueensToPlace(count) => queens_to_place = Some(count),
            Opcode::QueenBoard {
                origin,
                size_in_cells,
            } => board = Some((origin, size_in_cells)),
            _ => {}
        }
    }

    let (Some((board_origin, board_size_in_cells)), Some(queens_to_place), Some(rule)) =
        (board, queens_to_place, rule)
    else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing required Queen puzzle data",
        ));
    };

    Ok(QueenPuzzle {
        rule,
        board_origin,
        fixed_queens,
        queens_to_place,
        board_size_in_cells,
    })
}

fn parse_match(commands: Vec<Opcode>) -> io::Result<MatchPuzzle> {
    let mut move_limit = None;
    let mut target_matches = Vec::new();
    let mut initial_matches = Vec::new();

    for opcode in commands {
        match opcode {
            Opcode::MoveLimit(limit) => move_limit = Some(limit),
            Opcode::TargetMatch(target) => target_matches.push(target),
            Opcode::InitialMatch(placement) => initial_matches.push(placement),
            _ => {}
        }
    }

    if let Some(move_limit) = move_limit
        && !initial_matches.is_empty()
        && !target_matches.is_empty()
    {
        return Ok(MatchPuzzle {
            move_limit,
            target_matches,
            initial_matches,
        });
    }

    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "A Match puzzle requires a move limit and both match layouts",
    ))
}

fn parse_coin(commands: Vec<Opcode>) -> io::Result<CoinPuzzle> {
    let mut move_limit = None;
    let mut answer_positions = Vec::new();
    let mut initial_positions = Vec::new();

    for opcode in commands {
        match opcode {
            Opcode::MoveLimit(moves) => {
                move_limit = Some(moves);
            }
            Opcode::AnswerCoinPosition { x, y } => {
                answer_positions.push((x, y));
            }
            Opcode::InitialCoinPosition { x, y } => {
                initial_positions.push((x, y));
            }
            _ => {}
        }
    }

    if let Some(moves) = move_limit
        && !answer_positions.is_empty()
        && !initial_positions.is_empty()
        && initial_positions.len() == answer_positions.len()
    {
        return Ok(CoinPuzzle {
            moves,
            answer_positions,
            initial_positions,
        });
    }

    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "Missing or invalid coin puzzle data",
    ))
}

fn parse_cup(commands: Vec<Opcode>) -> io::Result<CupPuzzle> {
    let mut pitchers = Vec::new();
    let mut liquid_color = None;

    for opcode in commands {
        match opcode {
            Opcode::Pitcher(pitcher) => {
                pitchers.push(pitcher);
            }
            Opcode::LiquidColor { r, g, b } => {
                liquid_color = Some((r, g, b));
            }
            _ => {}
        }
    }

    if pitchers.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing or invalid cup puzzle data",
        ));
    }

    Ok(CupPuzzle {
        pitchers,
        liquid_color,
    })
}

fn parse_connect(commands: Vec<Opcode>) -> io::Result<ConnectPuzzle> {
    let mut grid_origin = None;
    let mut blocked_rectangles = Vec::new();
    let mut connect_pairs: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();

    for opcode in commands {
        match opcode {
            Opcode::GridOrigin { x, y } => {
                grid_origin = Some((x, y));
            }
            Opcode::BlockedRectangle(rect) => {
                blocked_rectangles.push(rect);
            }
            Opcode::ConnectPair { id, cell } => {
                connect_pairs.entry(id).or_default().push(cell);
            }
            _ => {}
        }
    }

    let Some(grid_origin) = grid_origin else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing or invalid connect puzzle data",
        ));
    };

    if blocked_rectangles.is_empty() || connect_pairs.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing or invalid connect puzzle data",
        ));
    }

    let pairs = connect_pairs
        .into_iter()
        .map(|(id, cells)| {
            let endpoint_cells: [(u32, u32); 2] = cells.try_into().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid endpoint cells")
            })?;

            Ok(ConnectPair { id, endpoint_cells })
        })
        .collect::<io::Result<_>>()?;

    Ok(ConnectPuzzle {
        pairs,
        grid_origin,
        blocked_rectangles,
    })
}

fn parse_cut(commands: Vec<Opcode>) -> io::Result<CutPuzzle> {
    let mut rule_mode = None;
    let mut board_size = None;
    let mut board_origin = None;

    for opcode in &commands {
        match opcode {
            Opcode::RuleMode(mode) => rule_mode = Some(*mode),
            Opcode::GridOrigin { x, y } => board_origin = Some((*x, *y)),
            Opcode::BoardSize { width, height } => board_size = Some((*width, *height)),
            _ => {}
        }
    }

    let (Some(board_origin), Some(board_size), Some(rule_mode)) =
        (board_origin, board_size, rule_mode)
    else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "The Cut Puzzle requires a board origin, a board size, and a rule mode",
        ));
    };

    let mut cut = CutPuzzle {
        rule_mode,
        board_size,
        board_origin,
        ink_color: None,
        move_limit: None,
        masks: Vec::new(),
        board_parameter: None,
        coordinate_scale: None,
        first_line_color: None,
        snap_points: Vec::new(),
        second_line_color: None,
        answer_segments: Vec::new(),
        allow_diagonal_segments: false,
        use_live_board_for_question_intro: false,
    };

    for opcode in commands {
        match opcode {
            Opcode::CutMask(mask) => cut.masks.push(mask),
            Opcode::MoveLimit(limit) => cut.move_limit = Some(limit),
            Opcode::AllowDiagonalSegments => cut.allow_diagonal_segments = true,
            Opcode::CutSnapPoint(point) => cut.snap_points.push(point),
            Opcode::InkColor(color) => cut.ink_color = Some(color),
            Opcode::CoordinateScale(scale) => cut.coordinate_scale = Some(scale),
            Opcode::CutBoardParameter(value) => cut.board_parameter = Some(value),
            Opcode::FirstLineColor(color) => cut.first_line_color = Some(color),
            Opcode::UseLiveBoardForQuestionIntro => cut.use_live_board_for_question_intro = true,
            Opcode::SecondLineColor(color) => cut.second_line_color = Some(color),
            Opcode::CutAnswerSegment(segment) => cut.answer_segments.push(segment),
            _ => {}
        }
    }

    Ok(cut)
}

fn parse_drag(commands: Vec<Opcode>) -> io::Result<DragPuzzle> {
    let mut drag = DragPuzzle {
        ink_color: None,
        pieces: Vec::new(),
        distance_tolerance: None,
        answer_points: Vec::new(),
    };

    for opcode in commands {
        match opcode {
            Opcode::DragPiece(piece) => drag.pieces.push(piece),
            Opcode::AnswerPoint(point) => drag.answer_points.push(point),
            Opcode::InkColor(color) => drag.ink_color = Some(color),
            Opcode::DragDistanceTolerance(tolerance) => drag.distance_tolerance = Some(tolerance),
            _ => {}
        }
    }

    if drag.pieces.is_empty() || drag.answer_points.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "A Drag Puzzle requires at least one piece and one answer point",
        ));
    }

    Ok(drag)
}

fn parse_draw_input2(commands: &[Opcode]) -> io::Result<DrawInput2Puzzle> {
    let mut highest_field_index = None;
    let mut ink_color = None;
    let mut settings = None;
    let mut use_live_board_for_question_intro = false;

    for opcode in commands {
        match *opcode {
            Opcode::InkColor(color) => ink_color = Some(color),
            Opcode::UseLiveBoardForQuestionIntro => use_live_board_for_question_intro = true,
            Opcode::DrawFieldAnswer { index, .. } | Opcode::DrawFieldLayout { index, .. } => {
                highest_field_index = highest_field_index.max(Some(index));
            }
            Opcode::DrawInputSettings {
                field_count,
                character_mode,
            } => {
                settings = Some((character_mode, field_count));
            }
            _ => {}
        }
    }

    let Some((character_mode, field_count)) = settings else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing Draw Input2 settings",
        ));
    };

    if !(1..=3).contains(&field_count) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Draw Input2 requires one to three fields",
        ));
    }
    if let Some(index) = highest_field_index
        && index >= field_count
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Draw Input2 field index {index} is out of range"),
        ));
    }

    let fields = (0..field_count)
        .map(|index| {
            draw_field(commands, index).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Missing the layout or answer for Draw Input2 field {index}"),
                )
            })
        })
        .collect::<io::Result<_>>()?;

    Ok(DrawInput2Puzzle {
        fields,
        ink_color,
        character_mode,
        use_live_board_for_question_intro,
    })
}

fn draw_field(commands: &[Opcode], index: u32) -> Option<DrawField> {
    let (position, max_characters) = commands.iter().rev().find_map(|opcode| match *opcode {
        Opcode::DrawFieldLayout {
            position,
            index: field,
            max_characters,
        } if field == index => Some((position, max_characters)),
        _ => None,
    })?;

    let answer = commands.iter().rev().find_map(|opcode| match opcode {
        Opcode::DrawFieldAnswer {
            answer,
            index: field,
        } if *field == index => Some(answer),
        _ => None,
    })?;

    Some(DrawField {
        position,
        max_characters,
        answer: answer.clone(),
    })
}
