use std::{collections::HashMap, io, str::FromStr};

use crate::gds::{GdsReader, Opcode};

#[derive(Debug)]
pub struct Puzzle {
    pub hints: u32,
    pub handler: Handler,
    pub judge: Option<Character>,
    pub puzzle_art: Option<PuzzleArt>,
    pub correct_answer_art: Option<CorrectAnswerArt>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Character {
    Luke,
    Layton,
}

#[derive(Debug)]
pub enum Handler {
    Cup(CupPuzzle),
    Cut(CutPuzzle),
    Coin(CoinPuzzle),
    Drag(DragPuzzle),
    Connect(ConnectPuzzle),
    FreeButton(Vec<AnswerButton>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerKind {
    Cut,
    Cup,
    Coin,
    Drag,
    Connect,
    FreeButton,
}

impl FromStr for HandlerKind {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Cup" => Ok(Self::Cup),
            "Coin" => Ok(Self::Coin),
            "Cut Puzzle" => Ok(Self::Cut),
            "Connect" => Ok(Self::Connect),
            "Drag Puzzle" => Ok(Self::Drag),
            "Free Button" => Ok(Self::FreeButton),
            _ => Err(()),
        }
    }
}

#[derive(Debug)]
pub struct PuzzleArt {
    pub asset: String,
    pub background_layer: u32,
}

#[derive(Debug)]
pub struct CorrectAnswerArt {
    pub puzzle_id: u32,
    pub is_localized: bool,
}

#[derive(Debug)]
pub struct AnswerButton {
    pub x: u32,
    pub y: u32,
    pub sprite: String,
    pub is_correct: bool,
}

#[derive(Debug)]
pub struct CoinPuzzle {
    pub moves: u32,
    pub answer_positions: Vec<(u32, u32)>,
    pub initial_positions: Vec<(u32, u32)>,
}

#[derive(Debug)]
pub struct ConnectPuzzle {
    pub pairs: Vec<ConnectPair>,
    pub grid_origin: (u32, u32),
    pub blocked_rectangles: Vec<[u32; 4]>,
}

#[derive(Debug)]
pub struct ConnectPair {
    pub id: u32,
    pub endpoint_cells: [(u32, u32); 2],
}

#[derive(Debug)]
pub struct CupPuzzle {
    pub pitchers: Vec<Pitcher>,
    pub liquid_color: Option<(u32, u32, u32)>,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub struct CutMask {
    pub code: u32,
    pub to: (u32, u32),
    pub from: (u32, u32),
}

#[derive(Debug)]
pub struct DragPuzzle {
    pub pieces: Vec<DragPiece>,
    pub answer_points: Vec<(u32, u32)>,
    pub distance_tolerance: Option<f32>,
    pub ink_color: Option<(u32, u32, u32)>,
}

#[derive(Debug)]
pub struct DragPiece {
    pub sprite: String,
    pub start: (u32, u32),
    pub animation: String,
}

#[derive(Debug)]
pub struct Pitcher {
    pub variant: u32,
    pub sprite: String,
    pub position: (u32, u32),
    pub target_tenths_of_liter: u32,
    pub capacity_tenths_of_liter: u32,
}

impl Puzzle {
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
            Some(HandlerKind::Cup) => Handler::Cup(parse_cup(commands)?),
            Some(HandlerKind::Cut) => Handler::Cut(parse_cut(commands)?),
            Some(HandlerKind::Coin) => Handler::Coin(parse_coin(commands)?),
            Some(HandlerKind::Drag) => Handler::Drag(parse_drag(commands)?),
            Some(HandlerKind::Connect) => Handler::Connect(parse_connect(commands)?),
            Some(HandlerKind::FreeButton) => Handler::FreeButton(parse_free_button(commands)),
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Missing handler",
                ));
            }
        };

        Ok(Self {
            judge,
            handler,
            puzzle_art,
            correct_answer_art,
            hints: hints
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Missing hints"))?,
        })
    }
}

fn parse_free_button(commands: Vec<Opcode>) -> Vec<AnswerButton> {
    commands
        .into_iter()
        .filter_map(|opcode| match opcode {
            Opcode::AnswerButton(button) => Some(button),
            _ => None,
        })
        .collect()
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
    };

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
            Opcode::CutRuleMode(mode) => rule_mode = Some(*mode),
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
            Opcode::InkColor(color) => drag.ink_color = Some(color),
            Opcode::DragAnswerPoint(point) => drag.answer_points.push(point),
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
