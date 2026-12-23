//! Utility meter photos read by a vision model, with the code checking every reading.
//!
//! The model reads the display twice in two different ways (the whole number, then digit by digit).
//! The two readings must agree, have the meter's number of digits, not go below last month's reading,
//! and not jump far above the household's usual use. Anything else goes to a person with the photo.
//!
//! The sample photos are drawn by this crate: seven-segment LCD displays with noise, glare, slant
//! and, in one case, a dead segment. [`png`] writes them without any image library.

use czai::llm::{self, Error, Llm, Request};
use czai::ml::Rng;
use serde_json::{Value, json};

pub const DIGITS: usize = 6;

/// Which segments are lit for each digit: a top, b top right, c bottom right, d bottom, e bottom
/// left, f top left, g middle.
const SEGMENTS: [&str; 10] = [
    "abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg",
];

/// A grey-scale picture.
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<f64>,
}

impl Image {
    fn new(width: usize, height: usize, value: f64) -> Self {
        Image {
            width,
            height,
            pixels: vec![value; width * height],
        }
    }

    /// Fills a rectangle, leaning right by `slant` pixels per pixel of height above `base`.
    fn fill(&mut self, (x0, y0, x1, y1): (f64, f64, f64, f64), value: f64, slant: f64, base: f64) {
        for y in y0.max(0.0) as usize..(y1.min(self.height as f64)) as usize {
            let shift = (base - y as f64) * slant;
            for x in (x0 + shift).max(0.0) as usize..((x1 + shift).min(self.width as f64)) as usize
            {
                self.pixels[y * self.width + x] = value;
            }
        }
    }

    fn blur(&mut self) {
        let mut out = self.pixels.clone();
        for y in 1..self.height - 1 {
            for x in 1..self.width - 1 {
                let mut sum = 0.0;
                for dy in [-1i64, 0, 1] {
                    for dx in [-1i64, 0, 1] {
                        sum += self.pixels
                            [(y as i64 + dy) as usize * self.width + (x as i64 + dx) as usize];
                    }
                }
                out[y * self.width + x] = sum / 9.0;
            }
        }
        self.pixels = out;
    }

    pub fn png(&self) -> Vec<u8> {
        let bytes: Vec<u8> = self
            .pixels
            .iter()
            .map(|v| v.round().clamp(0.0, 255.0) as u8)
            .collect();
        png::grey(self.width, self.height, &bytes)
    }
}

/// How a sample display looks.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// LCD background brightness and lit-segment brightness.
    pub background: f64,
    pub ink: f64,
    pub noise: f64,
    pub glare: f64,
    pub slant: f64,
    /// A segment that no longer lights: (digit position, segment letter).
    pub dead: Option<(usize, char)>,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            background: 192.0,
            ink: 45.0,
            noise: 6.0,
            glare: 0.0,
            slant: 0.08,
            dead: None,
        }
    }
}

/// Photo size: 1 gives 418 × 164 pixels. At 2 the local model read fewer digits right (1 of 12, not
/// 5) and two wrong readings passed every check.
pub const SCALE: f64 = 1.0;

/// Draws a six-digit LCD meter display. Unlit segments stay faintly visible, as on real LCDs.
pub fn draw(reading: &str, look: Look, seed: u64) -> Image {
    let k = SCALE;
    let (w, h, t, gap, margin, frame) =
        (44.0 * k, 80.0 * k, 10.0 * k, 14.0 * k, 18.0 * k, 24.0 * k);
    let n = reading.chars().count() as f64;
    let width = (2.0 * frame + 2.0 * margin + n * w + (n - 1.0) * gap) as usize;
    let height = (2.0 * frame + 2.0 * margin + h) as usize;
    let mut img = Image::new(width, height, 85.0);
    img.fill(
        (frame, frame, width as f64 - frame, height as f64 - frame),
        look.background,
        0.0,
        0.0,
    );
    let ghost = look.background - 14.0;
    let top = frame + margin;
    let g = 2.0 * k; // gap between neighbouring segments
    for (i, c) in reading.chars().enumerate() {
        let d = c.to_digit(10).unwrap_or(8) as usize;
        let x = frame + margin + i as f64 * (w + gap);
        let mid = top + h / 2.0;
        for seg in "abcdefg".chars() {
            let lit = SEGMENTS[d].contains(seg) && look.dead != Some((i, seg));
            let rect = match seg {
                'a' => (x + t + g, top, x + w - t - g, top + t),
                'b' => (x + w - t, top + t + g, x + w, mid - g),
                'c' => (x + w - t, mid + g, x + w, top + h - t - g),
                'd' => (x + t + g, top + h - t, x + w - t - g, top + h),
                'e' => (x, mid + g, x + t, top + h - t - g),
                'f' => (x, top + t + g, x + t, mid - g),
                _ => (x + t + g, mid - t / 2.0, x + w - t - g, mid + t / 2.0),
            };
            img.fill(
                rect,
                if lit { look.ink } else { ghost },
                look.slant,
                top + h,
            );
        }
    }
    img.blur();
    let mut rng = Rng::new(seed);
    let glare_x = rng.range(0, width as i64) as f64;
    for y in 0..height {
        for x in 0..width {
            let p = &mut img.pixels[y * width + x];
            let dx = (x as f64 - glare_x) / (width as f64 / 5.0);
            *p += look.glare * (-dx * dx).exp() + rng.normal(0.0, look.noise);
        }
    }
    img
}

/// A meter, last month's reading and the household's usual monthly use.
pub struct Meter {
    pub last: u32,
    pub usual: u32,
}

/// Readings more than this many times the usual use go to a person (a leak, or a misread digit).
pub const MAX_RATIO: f64 = 3.0;

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Accepted {
        reading: u32,
        used: u32,
    },
    Check {
        reason: String,
        whole: Option<String>,
        by_digit: Option<String>,
    },
}

fn whole_schema() -> Value {
    json!({"type": "object", "properties": {"reading": {"type": "string"}}, "required": ["reading"], "additionalProperties": false})
}

fn digit_schema() -> Value {
    let digits: Vec<String> = (0..10).map(|d| d.to_string()).collect();
    let properties: serde_json::Map<String, Value> = (1..=DIGITS)
        .map(|i| (format!("digit_{i}"), json!({"enum": digits})))
        .collect();
    let required: Vec<String> = (1..=DIGITS).map(|i| format!("digit_{i}")).collect();
    json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false})
}

const SYSTEM: &str = "You read electricity meters from photos taken by staff. Report exactly what the display shows. Reply with JSON only.";

/// First reading: the whole number at once.
pub fn read_whole(llm: &dyn Llm, png: &[u8]) -> Result<String, Error> {
    let prompt = format!(
        "The meter has a {DIGITS}-digit display. What number does it show? Include leading zeros. Answer as {{\"reading\": \"<{DIGITS} digits>\"}}."
    );
    let schema = whole_schema();
    let answer = llm::json_from(
        llm,
        &Request::new(SYSTEM)
            .user_with_png(png, prompt)
            .schema(schema.clone()),
        &schema,
    )?;
    Ok(answer["reading"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect())
}

/// Second reading: one digit at a time, left to right.
pub fn read_by_digit(llm: &dyn Llm, png: &[u8]) -> Result<String, Error> {
    let prompt = format!(
        "Read the {DIGITS} digits on the display one at a time, from left to right: digit_1 is the leftmost."
    );
    let schema = digit_schema();
    let answer = llm::json_from(
        llm,
        &Request::new(SYSTEM)
            .user_with_png(png, prompt)
            .schema(schema.clone()),
        &schema,
    )?;
    Ok((1..=DIGITS)
        .map(|i| {
            answer[format!("digit_{i}")]
                .as_str()
                .unwrap_or("?")
                .to_string()
        })
        .collect())
}

/// The code's decision on two readings of one photo.
pub fn check(meter: &Meter, whole: &str, by_digit: &str) -> Outcome {
    let ask = |reason: String| Outcome::Check {
        reason,
        whole: Some(whole.to_string()),
        by_digit: Some(by_digit.to_string()),
    };
    if whole.len() != DIGITS || !whole.chars().all(|c| c.is_ascii_digit()) {
        return ask(format!("the reading \"{whole}\" is not {DIGITS} digits"));
    }
    if whole != by_digit {
        return ask(format!("the two readings disagree: {whole} and {by_digit}"));
    }
    let reading: u32 = whole.parse().unwrap_or(0);
    if reading < meter.last {
        return ask(format!(
            "{reading} is below last month's {}: meter replaced, or a digit misread",
            meter.last
        ));
    }
    let used = reading - meter.last;
    if used as f64 > MAX_RATIO * meter.usual as f64 {
        return ask(format!(
            "{used} kWh is over {MAX_RATIO}× the usual {}: a leak, or a digit misread",
            meter.usual
        ));
    }
    Outcome::Accepted { reading, used }
}

/// Reads a photo twice and checks the readings.
pub fn read_meter(llm: &dyn Llm, png: &[u8], meter: &Meter) -> Outcome {
    let failed = |e: Error| Outcome::Check {
        reason: format!("the model gave no usable reading ({e})"),
        whole: None,
        by_digit: None,
    };
    let whole = match read_whole(llm, png) {
        Ok(w) => w,
        Err(e) => return failed(e),
    };
    let by_digit = match read_by_digit(llm, png) {
        Ok(d) => d,
        Err(e) => return failed(e),
    };
    check(meter, &whole, &by_digit)
}

/// A sample photo: the meter's true reading, what its display shows, and the meter's history.
pub struct Sample {
    pub name: &'static str,
    pub truth: u32,
    pub look: Look,
    pub meter: Meter,
}

impl Sample {
    /// What the display shows; differs from the truth when a segment is dead.
    pub fn shown(&self) -> String {
        let digits = format!("{:0width$}", self.truth, width = DIGITS);
        let Some((pos, seg)) = self.look.dead else {
            return digits;
        };
        digits
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if i != pos {
                    return c;
                }
                let lit: String = SEGMENTS[c.to_digit(10).unwrap() as usize]
                    .chars()
                    .filter(|s| *s != seg)
                    .collect();
                SEGMENTS
                    .iter()
                    .position(|s| *s == lit)
                    .map_or('?', |d| char::from_digit(d as u32, 10).unwrap())
            })
            .collect()
    }

    /// The photo: the true digits drawn with the dead segment, if any, left unlit.
    pub fn png(&self, seed: u64) -> Vec<u8> {
        draw(
            &format!("{:0width$}", self.truth, width = DIGITS),
            self.look,
            seed,
        )
        .png()
    }
}

pub fn samples() -> Vec<Sample> {
    let base = Look::default();
    let m = |last, usual| Meter { last, usual };
    vec![
        Sample {
            name: "Clear photo",
            truth: 4182,
            look: base,
            meter: m(4031, 150),
        },
        Sample {
            name: "Clear photo",
            truth: 12907,
            look: base,
            meter: m(12760, 140),
        },
        Sample {
            name: "Leading zeros",
            truth: 958,
            look: base,
            meter: m(830, 125),
        },
        Sample {
            name: "Clear photo",
            truth: 38416,
            look: Look { slant: 0.0, ..base },
            meter: m(38255, 170),
        },
        Sample {
            name: "Clear photo",
            truth: 105273,
            look: base,
            meter: m(105098, 180),
        },
        Sample {
            name: "Repeated digits",
            truth: 67789,
            look: base,
            meter: m(67610, 175),
        },
        Sample {
            name: "Low contrast",
            truth: 21450,
            look: Look {
                background: 150.0,
                ink: 95.0,
                ..base
            },
            meter: m(21320, 130),
        },
        Sample {
            name: "Noise and glare",
            truth: 90061,
            look: Look {
                noise: 22.0,
                glare: 70.0,
                ..base
            },
            meter: m(89903, 160),
        },
        Sample {
            name: "Below last month",
            truth: 33120,
            look: base,
            meter: m(33415, 150),
        },
        Sample {
            name: "Four times usual",
            truth: 54870,
            look: base,
            meter: m(54210, 150),
        },
        Sample {
            name: "Strong slant",
            truth: 76543,
            look: Look { slant: 0.2, ..base },
            meter: m(76398, 140),
        },
        Sample {
            name: "Dead segment",
            truth: 18836,
            look: Look {
                dead: Some((3, 'g')),
                ..base
            },
            meter: m(18690, 150),
        },
    ]
}

/// PNG writing without an image library: stored (uncompressed) deflate blocks, CRC-32, Adler-32.
pub mod png {
    pub fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in bytes {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    pub fn adler32(bytes: &[u8]) -> u32 {
        let (mut a, mut b) = (1u32, 0u32);
        for &x in bytes {
            a = (a + x as u32) % 65521;
            b = (b + a) % 65521;
        }
        (b << 16) | a
    }

    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(kind);
        out.extend(data);
        let crc = crc32(&out[start..]);
        out.extend(crc.to_be_bytes());
    }

    /// An 8-bit grey-scale PNG.
    pub fn grey(width: usize, height: usize, pixels: &[u8]) -> Vec<u8> {
        let mut raw = Vec::with_capacity((width + 1) * height);
        for row in pixels.chunks(width) {
            raw.push(0); // filter: none
            raw.extend(row);
        }
        let mut zlib = vec![0x78, 0x01];
        let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
        for (i, block) in blocks.iter().enumerate() {
            zlib.push(u8::from(i + 1 == blocks.len()));
            let len = block.len() as u16;
            zlib.extend(len.to_le_bytes());
            zlib.extend((!len).to_le_bytes());
            zlib.extend(*block);
        }
        zlib.extend(adler32(&raw).to_be_bytes());
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let mut header = Vec::new();
        header.extend((width as u32).to_be_bytes());
        header.extend((height as u32).to_be_bytes());
        header.extend([8, 0, 0, 0, 0]); // 8-bit, grey, deflate, no filter, no interlace
        chunk(&mut out, b"IHDR", &header);
        chunk(&mut out, b"IDAT", &zlib);
        chunk(&mut out, b"IEND", &[]);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn png_checksums_match_known_values() {
        assert_eq!(png::crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(png::adler32(b"Wikipedia"), 0x11E6_0398);
        let file = png::grey(2, 2, &[0, 255, 255, 0]);
        assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&file[file.len() - 4..], &0xAE42_6082u32.to_be_bytes()); // CRC of an empty IEND
    }

    #[test]
    fn a_dead_segment_changes_what_the_display_shows() {
        let s = samples();
        let dead = s.iter().find(|s| s.look.dead.is_some()).unwrap();
        assert_eq!(dead.shown(), "018036");
        assert_eq!(s[2].shown(), "000958");
    }

    #[test]
    fn code_checks_every_reading() {
        let m = Meter {
            last: 4031,
            usual: 150,
        };
        assert_eq!(
            check(&m, "004182", "004182"),
            Outcome::Accepted {
                reading: 4182,
                used: 151
            }
        );
        assert!(
            matches!(check(&m, "004182", "004132"), Outcome::Check { reason, .. } if reason.contains("disagree"))
        );
        assert!(
            matches!(check(&m, "4182", "4182"), Outcome::Check { reason, .. } if reason.contains("not 6 digits"))
        );
        assert!(
            matches!(check(&m, "003990", "003990"), Outcome::Check { reason, .. } if reason.contains("below"))
        );
        assert!(
            matches!(check(&m, "004900", "004900"), Outcome::Check { reason, .. } if reason.contains("usual"))
        );
    }

    #[test]
    fn reads_twice_and_sends_the_photo_both_times() {
        let llm = Scripted::new()
            .json(json!({"reading": "004182"}))
            .json(json!({"digit_1": "0", "digit_2": "0", "digit_3": "4", "digit_4": "1", "digit_5": "8", "digit_6": "2"}));
        let s = &samples()[0];
        assert_eq!(
            read_meter(&llm, &s.png(1), &s.meter),
            Outcome::Accepted {
                reading: 4182,
                used: 151
            }
        );
        let sent = llm.requests();
        assert_eq!(sent.len(), 2);
        assert!(
            sent.iter()
                .all(|r| r.messages[0]["content"][0]["type"] == "image")
        );
    }
}
