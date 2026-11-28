use std::{fs, io, path::Path};

use crate::puzzle::{Character, CorrectAnswerArt, HandlerKind, Pitcher, PuzzleArt};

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
        let opcode = match self.next_value()? {
            Item::Opcode(opcode) => opcode,
            Item::Eof => {
                if self.len() != 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Bytes remain after the GDS end marker",
                    ));
                }
                return Ok(None);
            }
            Item::Value(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Expected a command or the GDS end marker",
                ));
            }
        };

        let mut values = Vec::new();

        while let Some(value) = self.next_value_if(|next| match next {
            Item::Value(value) => Ok(value),
            other => Err(other),
        })? {
            values.push(value);
        }

        Ok(Some(Opcode::build(opcode, values)?))
    }

    fn next_value(&mut self) -> io::Result<Item> {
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

    fn next_value_if<T>(
        &mut self,
        extract: impl FnOnce(Item) -> Result<T, Item>,
    ) -> io::Result<Option<T>> {
        let next = self.next_value()?;

        match extract(next) {
            Ok(value) => Ok(Some(value)),
            Err(next) => {
                self.peeked = Some(next);
                Ok(None)
            }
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

#[derive(Debug, PartialEq, Eq)]
enum Item {
    Eof,
    Value(Value),
    Opcode(u16),
}

#[derive(Debug, PartialEq, Eq)]
enum Value {
    Int(u32),
    String(String),
}

pub enum Opcode {
    Hints(u32),
    MoveLimit(u32),
    Judge(Character),
    Pitcher(Pitcher),
    PuzzleArt(PuzzleArt),
    Handler(HandlerKind),
    BlockedRectangle([u32; 4]),
    CorrectAnswerArt(CorrectAnswerArt),
    ConnectPair {
        id: u32,
        cell: (u32, u32),
    },
    GridOrigin {
        x: u32,
        y: u32,
    },
    BoardSize {
        width: u32,
        height: u32,
    },
    InitialCoinPosition {
        x: u32,
        y: u32,
    },
    AnswerCoinPosition {
        x: u32,
        y: u32,
    },
    LiquidColor {
        r: u32,
        g: u32,
        b: u32,
    },
    AnswerButton {
        x: u32,
        y: u32,
        sprite: String,
        is_correct: bool,
    },
}

impl Opcode {
    fn build(opcode: u16, values: Vec<Value>) -> io::Result<Self> {
        macro_rules! parse {
            ([$($pattern:pat),* $(,)?] => $result:expr) => {{
                let values: Result<
                    [Value; { (&[$(stringify!($pattern)),*] as &[&str]).len() }],
                    _,
                > = values.try_into();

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
            102 => parse!(
                [] => Self::Judge(Character::Layton)
            ),
            103 => parse!(
                [] => Self::Judge(Character::Luke)
            ),
            163 => parse!(
                [Value::Int(x), Value::Int(y)] => Self::GridOrigin { x, y }
            ),
            164 => parse!(
                [Value::Int(width), Value::Int(height)] => Self::BoardSize { width, height }
            ),
            27 => parse!(
                [Value::String(name)] => Self::Handler(name.parse().map_err(|()| io::Error::new(io::ErrorKind::InvalidData, format!("Failed to parse Handler from {name}")))?)
            ),
            28 => parse!(
                [Value::Int(hints)] => Self::Hints(hints)
            ),
            39 => parse!(
                [Value::Int(moves)] => Self::MoveLimit(moves)
            ),
            191 => parse!(
                [Value::Int(r), Value::Int(g),  Value::Int(b)] => Self::LiquidColor {
                    r,
                    g,
                    b,
                }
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
            41 => parse!(
                [Value::Int(x), Value::Int(y),  Value::Int(id)] => Self::ConnectPair {
                    id,
                    cell: (x, y)
                }
            ),
            40 => parse!(
                [Value::Int(x1), Value::Int(y1), Value::Int(x2), Value::Int(y2)] => Self::BlockedRectangle([x1, y1, x2, y2])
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
            93 => parse!(
                [
                    Value::Int(x),
                    Value::Int(y),
                    Value::String(sprite),
                    Value::Int(is_correct),
                    Value::Int(_),
                ] => Self::AnswerButton {
                    x,
                    y,
                    sprite,
                    is_correct: is_correct != 0,
                }
            ),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unknown opcode {opcode:#06X}"),
            )),
        }
    }
}
