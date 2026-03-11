use std::borrow::Cow;
use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;

pub const PLACE_HOLDER_DEFAULT: &str = "[?]";

pub struct Placeholder(pub String);

impl Default for Placeholder {
    fn default() -> Self {
        Self(PLACE_HOLDER_DEFAULT.into())
    }
}

impl Placeholder {
    pub fn deunicode<'a>(&self, original: &'a str) -> Cow<'a, str> {
        deunicode::deunicode_with_tofu_cow(original, self.0.as_str())
    }
}

impl Placeholder {
    pub fn converted2writer<W>(&self, original: &str, wtr: &mut W) -> Result<(), io::Error>
    where
        W: Write,
    {
        let converted: &str = &self.deunicode(original);
        writeln!(wtr, "{converted}")
    }

    pub fn write_all<I, W>(&self, original: I, mut wtr: W) -> Result<(), io::Error>
    where
        I: Iterator<Item = Result<String, io::Error>>,
        W: Write,
    {
        for rline in original {
            let line: String = rline?;
            self.converted2writer(&line, &mut wtr)?;
        }
        wtr.flush()
    }

    pub fn stdin2converted2writer(&self) -> Result<(), io::Error> {
        let il = io::stdin().lock();
        let lines = il.lines();

        let o = io::stdout();
        let mut ol = o.lock();

        self.write_all(lines, BufWriter::new(&mut ol))?;

        ol.flush()
    }
}
