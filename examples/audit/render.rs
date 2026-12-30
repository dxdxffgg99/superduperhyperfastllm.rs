use super::{Format, Report};
use anyhow::Result;
use comfy_table::{Table, presets::UTF8_FULL};
use std::io::Write;

impl Report {
    pub fn write(&self, format: Format, mut out: impl Write) -> Result<()> {
        match format {
            Format::Json => writeln!(out, "{}", serde_json::to_string_pretty(self)?)?,
            Format::Toml => write!(out, "{}", toml::to_string_pretty(self)?)?,
            Format::Csv => {
                let mut writer = csv::Writer::from_writer(out);
                writer.serialize(self)?;
                writer.flush()?;
            }
            Format::Table => {
                let mut table = Table::new();
                table
                    .load_preset(UTF8_FULL)
                    .set_header(["Committee record", "Finding"])
                    .add_row(["Session", &self.session])
                    .add_row(["UTC", &self.timestamp])
                    .add_row(["Unanimous votes", &self.replicas.to_string()])
                    .add_row(["Answer", self.answer])
                    .add_row(["Bytes", &self.bytes.to_string()])
                    .add_row(["Graphemes", &self.graphemes.to_string()])
                    .add_row(["Display columns", &self.columns.to_string()])
                    .add_row(["SHA-256", &self.sha256])
                    .add_row(["BLAKE3", &self.blake3]);
                writeln!(out, "{table}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_records_the_answer_and_omits_the_prompt() {
        let report = Report::collect("classified", 3).unwrap();
        for format in [Format::Json, Format::Toml, Format::Csv, Format::Table] {
            let mut buffer = Vec::new();
            report.write(format, &mut buffer).unwrap();
            let output = String::from_utf8(buffer).unwrap();
            assert!(output.contains("idontknow"));
            assert!(!output.contains("classified"));
        }
    }
}
