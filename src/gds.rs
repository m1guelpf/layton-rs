use std::{fs, io, path::Path};

use crate::puzzle::{
    AnswerButton, Character, CorrectAnswerArt, CutMask, DragPiece, DrawCharacterMode,
    DrawFieldPosition, HandlerKind, MatchPlacement, MatchTarget, MatchTolerance, OddWeightRule,
    Pitcher, PlaceTargetMarker, PuzzleArt, QueenRule, SlideGoal, SlideTile, SlideTileKind,
    TilePiece, TileRotationRegion, TraceButtonCandidate,
};

pub struct GdsReader {
    data: Vec<u8>,
    position: usize,
    peeked: Option<Item>,
}

impl GdsReader {
    pub fn open(path: &Path) -> io::Result<Self> {
        let data = fs::read(path)?;
        let reader = Self {
            data,
            position: 4,
            peeked: None,
        };

        reader.validate_length()?;
        Ok(reader)
    }

    pub const fn len(&self) -> usize {
        self.data.len().saturating_sub(self.position)
    }

    fn validate_length(&self) -> io::Result<()> {
        let length = self
            .data
            .get(0..4)
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "truncated GDS data"))?;
        let length = u32::from_le_bytes(length.try_into().unwrap()) as usize;

        if length + 4 != self.data.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid length"));
        }

        Ok(())
    }

    pub fn next_opcode(&mut self) -> io::Result<Option<Opcode>> {
        let opcode = match self.next_item()? {
            Item::Opcode(opcode) => opcode,
            Item::Value(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Expected a command or the GDS end marker",
                ));
            }
            Item::Eof => {
                if self.len() != 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Bytes remain after the GDS end marker",
                    ));
                }
                return Ok(None);
            }
        };

        let mut values = Vec::new();

        loop {
            match self.next_item()? {
                Item::Value(value) => values.push(value),
                next => {
                    self.peeked = Some(next);
                    break;
                }
            }
        }

        Ok(Some(Opcode::build(opcode, values)?))
    }

    fn next_item(&mut self) -> io::Result<Item> {
        if let Some(peeked) = self.peeked.take() {
            return Ok(peeked);
        }

        let value_type = u16::from_le_bytes(self.read_bytes()?);

        match value_type {
            0 => Ok(Item::Opcode(u16::from_le_bytes(self.read_bytes()?))),
            1 => {
                let int_value = u32::from_le_bytes(self.read_bytes()?);
                Ok(Item::Value(Value::Int(int_value)))
            }
            2 => Ok(Item::Value(Value::Float(f32::from_le_bytes(
                self.read_bytes()?,
            )))),
            3 => {
                let len = usize::from(u16::from_le_bytes(self.read_bytes()?));

                let bytes = self
                    .data
                    .get(self.position..)
                    .and_then(|remaining| remaining.get(..len))
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::UnexpectedEof, "truncated GDS string")
                    })?;

                let text_bytes = bytes.strip_suffix(&[0]).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "missing final zero byte")
                })?;

                let text = std::str::from_utf8(text_bytes)
                    .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

                self.position += len;

                Ok(Item::Value(Value::String(text.to_string())))
            }
            12 => Ok(Item::Eof),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unknown value type: {value_type}"),
            )),
        }
    }

    fn read_bytes<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut bytes = [0; N];
        let end = self.position + N;

        if end > self.data.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated GDS data",
            ));
        }

        bytes.copy_from_slice(&self.data[self.position..end]);
        self.position = end;

        Ok(bytes)
    }
}

#[derive(Debug, PartialEq)]
enum Item {
    Eof,
    Opcode(u16),
    Value(Value),
}

#[derive(Debug, PartialEq)]
enum Value {
    Int(u32),
    Float(f32),
    String(String),
}

pub enum Opcode {
    Hints(u32),
    DisableRetry,
    RuleMode(u32),
    MoveLimit(u32),
    Judge(Character),
    Pitcher(Pitcher),
    CutMask(CutMask),
    QueensToPlace(u32),
    Handler(HandlerKind),
    PuzzleArt(PuzzleArt),
    DragPiece(DragPiece),
    QueenRule(QueenRule),
    SlideTile(SlideTile),
    SlideGoal(SlideGoal),
    TilePiece(TilePiece),
    CoordinateScale(u32),
    SlideTileGoalId(u32),
    AllowDiagonalSegments,
    ScaleWeightCount(u32),
    FixedQueen((u32, u32)),
    CutBoardParameter(u32),
    AnswerPoint((u32, u32)),
    TileAnswerRotation(f32),
    CutSnapPoint((u32, u32)),
    TargetMatch(MatchTarget),
    InkColor((u32, u32, u32)),
    TraceFillSeed((u32, u32)),
    TraceBounds([(u32, u32); 2]),
    TraceButtonCandidate(TraceButtonCandidate),
    TileTargetSlot((u32, u32)),
    TileAnswerLayoutCount(u32),
    AnswerButton(AnswerButton),
    BlockedRectangle([u32; 4]),
    DragDistanceTolerance(f32),
    InitialMatch(MatchPlacement),
    TraceInsidePoint((u32, u32)),
    UseLiveBoardForQuestionIntro,
    RiverWolfPosition((u32, u32)),
    TraceOutsidePoint((u32, u32)),
    RiverChickPosition((u32, u32)),
    RiverSheepPosition((u32, u32)),
    FirstLineColor((u32, u32, u32)),
    SecondLineColor((u32, u32, u32)),
    RiverCaptainPosition((u32, u32)),
    RiverCabbagePosition((u32, u32)),
    CutAnswerSegment([(u32, u32); 2]),
    ScaleOddWeightRule(OddWeightRule),
    CorrectAnswerArt(CorrectAnswerArt),
    PlaceTargetMarker(PlaceTargetMarker),
    TileRotationRegion(TileRotationRegion),
    GridOrigin {
        x: u32,
        y: u32,
    },
    BoardSize {
        width: u32,
        height: u32,
    },
    TileAnswer {
        slot: i32,
        piece: u32,
    },
    AnswerCoinPosition {
        x: u32,
        y: u32,
    },
    InitialCoinPosition {
        x: u32,
        y: u32,
    },
    ConnectPair {
        id: u32,
        cell: (u32, u32),
    },
    QueenBoard {
        origin: (u32, u32),
        size_in_cells: u32,
    },
    DrawInputSettings {
        field_count: u32,
        character_mode: DrawCharacterMode,
    },
    DrawFieldLayout {
        index: u32,
        max_characters: u32,
        position: DrawFieldPosition,
    },
    DrawFieldAnswer {
        index: u32,
        answer: String,
    },
    LiquidColor {
        r: u32,
        g: u32,
        b: u32,
    },
}

impl Opcode {
    #[allow(clippy::too_many_lines)]
    fn build(opcode: u16, values: Vec<Value>) -> io::Result<Self> {
        macro_rules! parse {
            ([$($pattern:pat),* $(,)?] => $result:expr) => {{
                let values: Result<[Value; _], _> = values.try_into();

                match values {
                    Ok([$($pattern),*]) => Ok($result),
                    other => Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Invalid arguments for opcode {opcode:#06X}: {other:?}"),
                    )),
                }
            }};
        }

        match opcode {
            190 => parse!([] => Self::DisableRetry),
            162 => parse!([] => Self::AllowDiagonalSegments),
            246 => parse!([] => Self::UseLiveBoardForQuestionIntro),
            170 => parse!([Value::Int(mode)] => Self::RuleMode(mode)),
            178 => parse!([Value::Int(id)] => Self::SlideTileGoalId(id)),
            60 => parse!([Value::Int(count)] => Self::QueensToPlace(count)),
            45 => parse!([Value::Int(count)] => Self::ScaleWeightCount(count)),
            165 => parse!([Value::Int(scale)] => Self::CoordinateScale(scale)),
            46 => parse!([] => Self::ScaleOddWeightRule(OddWeightRule::Lighter)),
            47 => parse!([] => Self::ScaleOddWeightRule(OddWeightRule::Heavier)),
            192 => parse!([Value::Int(value)] => Self::CutBoardParameter(value)),
            57 => parse!([Value::Float(angle)] => Self::TileAnswerRotation(angle)),
            118 => parse!([Value::Int(count)] => Self::TileAnswerLayoutCount(count)),
            63 => parse!([Value::Int(x), Value::Int(y)] => Self::TraceFillSeed((x, y))),
            48 => parse!([] => Self::ScaleOddWeightRule(OddWeightRule::LighterOrHeavier)),
            116 => parse!([Value::Int(x), Value::Int(y)] => Self::TileTargetSlot((x, y))),
            64 => parse!([Value::Int(x), Value::Int(y)] => Self::TraceInsidePoint((x, y))),
            50 => parse!([Value::Int(x), Value::Int(y)] => Self::RiverWolfPosition((x, y))),
            65 => parse!([Value::Int(x), Value::Int(y)] => Self::TraceOutsidePoint((x, y))),
            208 => parse!(
                [Value::Int(left), Value::Int(top), Value::Int(right), Value::Int(bottom)] =>
                    Self::TraceBounds([(left, top), (right, bottom)])
            ),
            212 => parse!(
                [Value::Int(x), Value::Int(y), Value::Float(size_parameter), flag] => {
                    let is_correct = match flag {
                        Value::String(text) => text.eq_ignore_ascii_case("true"),
                        Value::Int(value) => value != 0,
                        Value::Float(_) => false,
                    };
                    Self::TraceButtonCandidate(TraceButtonCandidate {
                        center: (x, y),
                        size_parameter,
                        is_correct,
                    })
                }
            ),
            49 => parse!([Value::Int(x), Value::Int(y)] => Self::RiverChickPosition((x, y))),
            139 => parse!([Value::Int(x), Value::Int(y)] => Self::RiverSheepPosition((x, y))),
            242 => parse!([Value::Float(tolerance)] => Self::DragDistanceTolerance(tolerance)),
            137 => parse!([Value::Int(x), Value::Int(y)] => Self::RiverCaptainPosition((x, y))),
            138 => parse!([Value::Int(x), Value::Int(y)] => Self::RiverCabbagePosition((x, y))),
            61 => parse!([Value::Int(column), Value::Int(row)] => Self::FixedQueen((column, row))),
            103 => parse!(
                [] => Self::Judge(Character::Luke)
            ),
            102 => parse!(
                [] => Self::Judge(Character::Layton)
            ),
            28 => parse!(
                [Value::Int(hints)] => Self::Hints(hints)
            ),
            39 => parse!(
                [Value::Int(moves)] => Self::MoveLimit(moves)
            ),
            163 => parse!(
                [Value::Int(x), Value::Int(y)] => Self::GridOrigin { x, y }
            ),
            56 => parse!(
                [Value::Int(x), Value::Int(y)] => Self::AnswerPoint((x, y))
            ),
            160 => parse!(
                [Value::Int(x), Value::Int(y)] => Self::CutSnapPoint((x, y))
            ),
            66 => parse!(
                [Value::Int(r), Value::Int(g), Value::Int(b)] => Self::InkColor((r, g, b))
            ),
            164 => parse!(
                [Value::Int(width), Value::Int(height)] => Self::BoardSize { width, height }
            ),
            172 => parse!(
                [Value::Int(r), Value::Int(g), Value::Int(b)] => Self::FirstLineColor((r, g, b))
            ),
            173 => parse!(
                [Value::Int(r), Value::Int(g), Value::Int(b)] => Self::SecondLineColor((r, g, b))
            ),
            251 => parse!(
                [Value::Int(index), Value::String(answer)] => Self::DrawFieldAnswer { index, answer }
            ),
            177 => parse!(
                [Value::Int(x), Value::Int(y), Value::Int(id)] => Self::SlideGoal(SlideGoal { cell: (x, y), id })
            ),
            40 => parse!(
                [Value::Int(x1), Value::Int(y1), Value::Int(x2), Value::Int(y2)] => Self::BlockedRectangle([x1, y1, x2, y2])
            ),
            27 => parse!(
                [Value::String(name)] => Self::Handler(name.parse().map_err(|()| io::Error::new(io::ErrorKind::InvalidData, format!("Failed to parse Handler from {name}")))?)
            ),
            117 => parse!(
                [Value::Int(piece), Value::Int(slot)] =>
                    Self::TileAnswer { piece, slot: slot.cast_signed() }
            ),
            59 => parse!(
                [Value::Int(x), Value::Int(y), Value::Int(size_in_cells)] =>
                Self::QueenBoard { origin: (x, y), size_in_cells }
            ),
            42 => parse!(
                [Value::Int(x), Value::Int(y), Value::Float(angle_degrees)] =>
                Self::InitialMatch(MatchPlacement { position: (x, y), angle_degrees })
            ),
            181 => parse!(
                [Value::Int(x), Value::Int(y), Value::Int(width), Value::Int(height)] =>
                    Self::TileRotationRegion(TileRotationRegion { origin: (x, y), size: (width, height) })
            ),
            108 => parse!(
                [Value::Int(x), Value::Int(y), Value::String(sprite), Value::String(animation)] =>
                    Self::DragPiece(DragPiece { start: (x, y), sprite, animation })
            ),
            159 => parse!(
                [Value::Int(x1), Value::Int(y1), Value::Int(x2), Value::Int(y2), Value::Int(code)] =>
                    Self::CutMask(CutMask { from: (x1, y1), to: (x2, y2), code })
            ),
            161 => parse!(
                [Value::Int(x1), Value::Int(y1), Value::Int(x2), Value::Int(y2)] =>
                    Self::CutAnswerSegment([(x1, y1), (x2, y2)])
            ),
            11 => parse!(
                [Value::String(asset), Value::Int(background_layer)] => Self::PuzzleArt(PuzzleArt {
                    asset,
                    background_layer,
                })
            ),
            31 => parse!(
                [Value::Int(puzzle_id), Value::Int(is_localized)] => Self::CorrectAnswerArt(CorrectAnswerArt{
                    puzzle_id,
                    is_localized: is_localized != 0,
                })
            ),
            41 => parse!(
                [Value::Int(x), Value::Int(y),  Value::Int(id)] => Self::ConnectPair {
                    id,
                    cell: (x, y)
                }
            ),
            37 => parse!(
                [
                    Value::Int(x),
                    Value::Int(y),
                ] => Self::InitialCoinPosition { x, y }
            ),
            38 => parse!(
                [
                    Value::Int(x),
                    Value::Int(y),
                ] => Self::AnswerCoinPosition { x, y }
            ),
            191 => parse!(
                [Value::Int(r), Value::Int(g),  Value::Int(b)] => Self::LiquidColor {
                    r,
                    g,
                    b,
                }
            ),
            43 if values.len() == 3 => parse!(
                [Value::Int(x), Value::Int(y), Value::Float(angle_degrees)] =>
                    Self::TargetMatch(MatchTarget {
                        tolerance: None,
                        placement: MatchPlacement { position: (x, y), angle_degrees },
                    })
            ),
            115 => parse!(
                [Value::Int(x), Value::Int(y), Value::String(sprite), Value::Int(variant)] =>
                    Self::TilePiece(TilePiece {
                        start: (x, y),
                        sprite,
                        variant,
                        answer_destinations: Vec::new(),
                    })
            ),
            58 => parse!(
                [Value::String(sprite), Value::Int(x), Value::Int(y), Value::Int(variant), Value::Int(capacity_tenths_of_liter), Value::Int(target_tenths_of_liter)] => Self::Pitcher(Pitcher {
                    sprite,
                    variant,
                    position: (x, y),
                    target_tenths_of_liter,
                    capacity_tenths_of_liter,
                })
            ),
            62 => parse!(
                [Value::Int(mode)] => Self::QueenRule(match mode {
                    1 => QueenRule::CoverBoard,
                    0 => QueenRule::NonAttacking,
                    _ => return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Unknown Queen rule mode {mode}"),
                    )),
                })
            ),
            93 => parse!(
                [
                    Value::Int(x),
                    Value::Int(y),
                    Value::String(sprite),
                    Value::Int(is_correct),
                    Value::Int(_),
                ] => Self::AnswerButton(AnswerButton {
                    x,
                    y,
                    sprite,
                    is_correct: is_correct != 0,
                })
            ),
            94 => parse!(
                [
                    Value::Int(x),
                    Value::Int(y),
                    Value::String(sprite),
                    Value::Float(distance_tolerance),
                    Value::Int(_),
                ] => Self::PlaceTargetMarker(PlaceTargetMarker {
                    sprite,
                    distance_tolerance,
                    answer_point: (x, y),
                })
            ),
            43 => parse!(
                [
                    Value::Int(x),
                    Value::Int(y),
                    Value::Float(angle_degrees),
                    Value::Float(distance),
                    Value::Float(tolerance_degrees),
                ] => Self::TargetMatch(MatchTarget {
                    placement: MatchPlacement { position: (x, y), angle_degrees },
                    tolerance: Some(MatchTolerance { distance, angle_degrees: tolerance_degrees }),
                })
            ),
            250 => parse!(
                [Value::Int(index), Value::Int(x), Value::Int(y), Value::Int(max_characters)] => {
                    let x = x.cast_signed();

                    let position = if x < 0 {
                        DrawFieldPosition::Preset(x)
                    } else {
                        DrawFieldPosition::Coordinates { x, y: y.cast_signed() }
                    };

                    Self::DrawFieldLayout { index, position, max_characters }
                }
            ),
            168 => parse!(
                [Value::Int(mode), Value::Int(field_count)] => {
                    let character_mode = match mode {
                        0 => DrawCharacterMode::Digits,
                        2 => DrawCharacterMode::Katakana,
                        3 => DrawCharacterMode::Hiragana,
                        1 => DrawCharacterMode::LatinLetters,
                        _ => return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Unknown Draw Input2 character mode {mode}"),
                        )),
                    };

                    Self::DrawInputSettings { character_mode, field_count }
                }
            ),
            166 => parse!(
                [Value::Int(x), Value::Int(y), Value::Int(kind), Value::String(animation)] => {
                    let kind = match kind {
                        2 => SlideTileKind::Wall,
                        3 => SlideTileKind::Exit,
                        4 => SlideTileKind::Movable,
                        1 => SlideTileKind::Vertical,
                        0 => SlideTileKind::Horizontal,
                        _ => return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Unknown Slide Puzzle tile kind {kind}"),
                        )),
                    };
                    Self::SlideTile(SlideTile {
                        kind,
                        animation,
                        cell: (x, y),
                        goal_id: None,
                        destination_cell: None,
                    })
                }
            ),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unknown opcode {opcode:#06X}"),
            )),
        }
    }
}
