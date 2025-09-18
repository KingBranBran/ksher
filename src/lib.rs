use std::collections::VecDeque;
use std::io::{self, BufRead};
use std::mem;
use std::{fs::File, io::BufReader};

pub trait ToKsh {
    fn to_ksh(&self) -> String;
}

pub enum InputType {
    BtA,
    BtB,
    BtC,
    BtD,
    FxL,
    FxR,
    VolL,
    VolR,
}

#[derive(PartialEq, Debug)]
pub struct ChartLine {
    a: char,
    b: char,
    c: char,
    d: char,
    l: char,
    r: char,
    vol_l: char,
    vol_r: char,
    lane_spin: String,
}

impl ChartLine {
    pub fn new() -> ChartLine {
        ChartLine {
            a: '0',
            b: '0',
            c: '0',
            d: '0',
            l: '0',
            r: '0',
            vol_l: '-',
            vol_r: '-',
            lane_spin: "".to_string(),
        }
    }

    /// Turns the line into a string, no newline character added.
    pub fn to_string(&self) -> String {
        let ChartLine {
            a,
            b,
            c,
            d,
            l,
            r,
            vol_l,
            vol_r,
            lane_spin,
        } = self;
        format!("{a}{b}{c}{d}|{l}{r}|{vol_l}{vol_r}{lane_spin}")
    }

    /// Replace any 0 (or -) with the corresponding entry in chart_line
    pub fn insert(&mut self, chart_line: ChartLine) {
        if self.a == '0' {
            self.a = chart_line.a
        };
        if self.b == '0' {
            self.b = chart_line.b
        };
        if self.c == '0' {
            self.c = chart_line.c
        };
        if self.d == '0' {
            self.d = chart_line.d
        };
        if self.l == '0' {
            self.l = chart_line.l
        };
        if self.r == '0' {
            self.r = chart_line.r
        };
        if self.vol_l == '-' {
            self.vol_l = chart_line.vol_l
        };
        if self.vol_r == '-' {
            self.vol_r = chart_line.vol_r
        };
        if self.lane_spin.is_empty() {
            self.lane_spin = chart_line.lane_spin
        };
    }

    /// Replace a single 0 (or -) with the corresponding entry in chart_line
    pub fn insert_single(&mut self, input_type: &InputType, c: char) {
        match input_type {
            InputType::BtA => self.a = c,
            InputType::BtB => self.b = c,
            InputType::BtC => self.c = c,
            InputType::BtD => self.d = c,
            InputType::FxL => self.l = c,
            InputType::VolR => self.r = c,
            InputType::VolL => self.vol_l = c,
            InputType::FxR => self.vol_r = c,
        }
    }

    /// Attempt to parse string into a chart line. If unsuccessful, simply returns None.
    pub fn try_parse(s: &str) -> Option<ChartLine> {
        let char_cout = s.chars().count();

        if char_cout < 10 {
            return None;
        }

        // Is not a char line if there is not 2 '|', and the rest of the first 10 characters are 0-9|A-Z|a-o
        if s.chars().take(10).filter(|c| *c == '|').count() != 2
            || s.chars()
                .take(10)
                .filter(|c| *c != '|')
                .any(|c| !ChartLine::is_chart_line_char(c))
        {
            return None;
        }

        let lane_spin = if char_cout > 10 {
            s.chars().skip(10).collect()
        } else {
            "".to_string()
        };

        // With all the previous checks, this should work.
        let [a, b, c, d, l, r, vol_l, vol_r] = s
            .chars()
            .filter(|c| *c != '|')
            .take(8)
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;

        Some(ChartLine {
            a,
            b,
            c,
            d,
            l,
            r,
            vol_l,
            vol_r,
            lane_spin,
        })
    }

    pub fn is_chart_line_char(c: char) -> bool {
        "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmno:-".contains(c)
    }
}

impl ToKsh for ChartLine {
    /// Prints the line, also appending a new line at the end.
    fn to_ksh(&self) -> String {
        self.to_string() + "\n"
    }
}

#[derive(PartialEq, Debug)]
pub enum KshLine {
    Option(String),
    Chart(ChartLine),
    Bar,
    Definition(String),
    Comment(String),
    Unknown(String),
}

impl From<&str> for KshLine {
    fn from(value: &str) -> Self {
        let value = value.trim().to_string();
        if value == "--" {
            KshLine::Bar
        } else if value.starts_with("#define_") {
            KshLine::Definition(value)
        } else if value.starts_with("//") {
            KshLine::Comment(value)
        } else if value.matches('=').count() == 1 {
            KshLine::Option(value)
        } else if let Some(x) = ChartLine::try_parse(&value) {
            KshLine::Chart(x)
        } else {
            Self::Unknown(value)
        }
    }
}

impl From<&String> for KshLine {
    fn from(value: &String) -> Self {
        KshLine::from(value.as_str())
    }
}

impl ToKsh for KshLine {
    fn to_ksh(&self) -> String {
        match self {
            Self::Chart(l) => l.to_ksh(),
            Self::Bar => String::from("--\r\n"),
            Self::Definition(s) | Self::Comment(s) | Self::Unknown(s) | Self::Option(s) => {
                s.to_string() + "\r\n"
            }
        }
    }
}

#[derive(PartialEq, Debug)]
pub struct Measure {
    lines: Vec<KshLine>,
}

impl Measure {
    pub fn chart_iter(&self) -> impl Iterator<Item = &ChartLine> {
        self.lines.iter().filter_map(|line| {
            if let KshLine::Chart(x) = line {
                Some(x)
            } else {
                None
            }
        })
    }

    pub fn chart_iter_mut(&mut self) -> impl Iterator<Item = &mut ChartLine> {
        self.lines.iter_mut().filter_map(|line| {
            if let KshLine::Chart(x) = line {
                Some(x)
            } else {
                None
            }
        })
    }

    pub fn chart_into_iter(self) -> impl Iterator<Item = ChartLine> {
        self.lines.into_iter().filter_map(|line| {
            if let KshLine::Chart(x) = line {
                Some(x)
            } else {
                None
            }
        })
    }

    pub fn chart_len(&self) -> usize {
        self.chart_iter().count()
    }

    /// Insert a whole measure just for one input. Does not overwrite, only replaces empty inputs.
    pub fn insert_single_input(
        &mut self,
        button: InputType,
        chars: &[char],
    ) -> Result<(), &'static str> {
        let old_measure_len = self.chart_len();
        let input_measure_len = chars.len();
        let new_measure_len = lcm(old_measure_len, input_measure_len);

        let old_gap = new_measure_len / old_measure_len;
        let input_gap = new_measure_len / input_measure_len;

        // take the old vector and replace it with a blank vector
        let mut old_lines: VecDeque<KshLine> = mem::take(&mut self.lines).into();

        // Do the old ones first, since we want to insert the new onto the old
        for x in 0..new_measure_len {
            // Every old_gap lines, use the old chart line
            let mut chart_line: ChartLine = if x % old_gap == 0 {
                // keep pushing lines until we reach the chart line, which we need to modify before pushing
                loop {
                    let line = old_lines.pop_front().ok_or(
                        "reached end of vector of original lines before end of processing.",
                    )?;

                    match line {
                        KshLine::Chart(x) => {
                            break x;
                        }
                        _ => {
                            self.lines.push(line);
                        }
                    }
                }
            // Otherwise create a new chart line
            } else {
                ChartLine::new()
            };

            // Now every new_gap lines, we need to insert the character into the chart line
            if x % input_gap == 0 {
                chart_line.insert_single(&button, chars[x / input_gap]);
            }

            // Finally push the chart line into the new vector
            self.lines.push(KshLine::Chart(chart_line));
        }

        // Push the rest of the lines if they exist
        for line in old_lines {
            self.lines.push(line);
        }

        Ok(())
    }
}

impl ToKsh for Measure {
    fn to_ksh(&self) -> String {
        let mut result = String::new();

        // Add the lines
        for line in &self.lines {
            result += &line.to_ksh();
        }

        result
    }
}

pub struct KshChart {
    header: Vec<KshLine>,
    measures: Vec<Measure>,
}

impl KshChart {
    pub fn load_chart(path: &str) -> io::Result<KshChart> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut current_line = String::new();

        // Process every line of the header
        let mut header = Vec::new();
        loop {
            current_line.clear();

            let result = reader.read_line(&mut current_line)?;

            if result == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Reached end of file before the end of header.",
                ));
            }

            // Strip the BOM from the start of the string if it exists
            // It also shadows current_line but it is only until the end of the loop
            let current_line = current_line.trim_start_matches("\u{feff}");

            let ksh_line = KshLine::from(current_line);

            // Check that the header only has valid lines
            if !matches!(
                ksh_line,
                KshLine::Option(_) | KshLine::Comment(_) | KshLine::Bar
            ) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Invalid line found within the header: '{}'", current_line,),
                ));
            }

            let is_header_end = matches!(ksh_line, KshLine::Bar);

            header.push(ksh_line);

            if is_header_end {
                break;
            }
        }

        // Now get every measure
        let mut measures = Vec::new();
        let mut current_measure = Vec::new();

        loop {
            current_line.clear();

            let result = reader.read_line(&mut current_line)?;

            if result == 0 {
                // Reached the end of the file AND the last line is a bar line, this is good!
                if current_measure.is_empty() {
                    break;
                }
                // Otherwise, we reached the end of the file before the end of a measure, this is invalid.
                else {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "Reached EOF before the end of a measure. This is not allowed.",
                    ));
                }
            }

            let ksh_line = KshLine::from(&current_line);

            // If this line cannot be parsed, throw an error
            if let KshLine::Unknown(_) = ksh_line {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Unable to process line: '{}'", current_line),
                ));
            }

            let is_measure_end = matches!(ksh_line, KshLine::Bar);

            current_measure.push(ksh_line);

            // Measure ends with a Bar every time, prepare a new measure
            if is_measure_end {
                measures.push(Measure {
                    lines: current_measure,
                });
                current_measure = Vec::new();
            }
        }

        Ok(KshChart { header, measures })
    }
}

impl ToKsh for KshChart {
    fn to_ksh(&self) -> String {
        let mut result = String::new();

        for line in &self.header {
            result += &line.to_ksh();
        }

        for measure in &self.measures {
            result += &measure.to_ksh();
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_line() {
        let line = ChartLine {
            a: '0',
            b: '1',
            c: '2',
            d: '0',
            l: '0',
            r: '1',
            vol_l: ':',
            vol_r: 'o',
            lane_spin: "".to_string(),
        };

        assert!(line.to_string() == "0120|01|:o");
    }

    #[test]
    fn input_line_ksh() {
        let line = ChartLine {
            a: '2',
            b: '0',
            c: '1',
            d: '2',
            l: '2',
            r: '0',
            vol_l: 'P',
            vol_r: '-',
            lane_spin: "this will not break cause ksm editor don't check this".to_string(),
        };

        assert!(
            line.to_ksh() == "2012|20|P-this will not break cause ksm editor don't check this\n"
        );
    }

    #[test]
    fn measure_single_insert() {
        let mut measure = Measure {
            lines: vec![
                KshLine::Option("beat=4/4".to_string()),
                KshLine::Chart(ChartLine::try_parse("0000|22|A:").unwrap()),
                KshLine::Chart(ChartLine::try_parse("0011|00|--trick").unwrap()),
                KshLine::Bar,
            ],
        };

        println!("before:\n{}", measure.to_ksh());

        let expected = Measure {
            lines: vec![
                KshLine::Option("beat=4/4".to_string()),
                KshLine::Chart(ChartLine::try_parse("1000|22|A:").unwrap()),
                KshLine::Chart(ChartLine::try_parse("0000|00|--").unwrap()),
                KshLine::Chart(ChartLine::try_parse("1000|00|--").unwrap()),
                KshLine::Chart(ChartLine::try_parse("1000|00|--").unwrap()),
                KshLine::Chart(ChartLine::try_parse("1011|00|--trick").unwrap()),
                KshLine::Chart(ChartLine::try_parse("0000|00|--").unwrap()),
                KshLine::Chart(ChartLine::try_parse("1000|00|--").unwrap()),
                KshLine::Chart(ChartLine::try_parse("0000|00|--").unwrap()),
                KshLine::Bar,
            ],
        };

        let bt_a_input = ['1', '0', '1', '1', '1', '0', '1', '0'];
        println!("inserting into button a: {:?}", bt_a_input);
        measure
            .insert_single_input(InputType::BtA, &bt_a_input)
            .unwrap();

        println!("after:\n{}\n{}", measure.to_ksh(), expected.to_ksh());

        assert_eq!(measure, expected);
    }
}

// helper functions
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let tmp = b;
        b = a % b;
        a = tmp;
    }
    a
}

fn lcm_from_gcd(a: usize, b: usize, gcd: usize) -> usize {
    if a == 0 || b == 0 {
        0
    } else {
        let sanity = a / gcd * b;
        sanity
    }
}

fn lcm(a: usize, b: usize) -> usize {
    let sanity = lcm_from_gcd(a, b, gcd(a, b));
    println!("{}", sanity);
    sanity
}
