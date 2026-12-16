use super::error::CavaError;
use common::constants::shell::cava::{
    CAVA_DEFAULT_ASCII_MAX_RANGE, CAVA_DEFAULT_BARS, CAVA_DEFAULT_BAR_DELIMITER,
    CAVA_DEFAULT_FRAMERATE, CAVA_DEFAULT_FRAME_DELIMITER, CAVA_MAX_BARS, CAVA_PROGRAM,
};
use common::enums::CavaInputMethod;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CavaConfig {
    program: String,
    bars: usize,
    framerate: u32,
    ascii_max_range: u32,
    input_method: Option<CavaInputMethod>,
    input_source: Option<String>,
    config_path: Option<PathBuf>,
    bar_delimiter: u8,
    frame_delimiter: u8,
}

impl Default for CavaConfig {
    fn default() -> Self {
        Self {
            program: CAVA_PROGRAM.to_string(),
            bars: CAVA_DEFAULT_BARS,
            framerate: CAVA_DEFAULT_FRAMERATE,
            ascii_max_range: CAVA_DEFAULT_ASCII_MAX_RANGE,
            input_method: None,
            input_source: None,
            config_path: None,
            bar_delimiter: CAVA_DEFAULT_BAR_DELIMITER,
            frame_delimiter: CAVA_DEFAULT_FRAME_DELIMITER,
        }
    }
}

impl CavaConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn builder() -> CavaConfigBuilder {
        CavaConfigBuilder::new()
    }

    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    #[must_use]
    pub fn bars(&self) -> usize {
        self.bars
    }

    #[must_use]
    pub fn framerate(&self) -> u32 {
        self.framerate
    }

    #[must_use]
    pub fn ascii_max_range(&self) -> u32 {
        self.ascii_max_range
    }

    #[must_use]
    pub fn input_method(&self) -> Option<CavaInputMethod> {
        self.input_method
    }

    #[must_use]
    pub fn input_source(&self) -> Option<&str> {
        self.input_source.as_deref()
    }

    #[must_use]
    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }

    #[must_use]
    pub fn bar_delimiter(&self) -> u8 {
        self.bar_delimiter
    }

    #[must_use]
    pub fn frame_delimiter(&self) -> u8 {
        self.frame_delimiter
    }

    pub fn validate(&self) -> Result<(), CavaError> {
        if self.program.trim().is_empty() {
            return Err(CavaError::Unavailable);
        }
        if self.bars == 0 || self.bars > CAVA_MAX_BARS {
            return Err(CavaError::InvalidBars(self.bars));
        }
        if self.framerate == 0 {
            return Err(CavaError::InvalidFramerate(self.framerate));
        }
        if self.ascii_max_range == 0 {
            return Err(CavaError::InvalidAsciiMaxRange(self.ascii_max_range));
        }
        if !valid_delimiter(self.bar_delimiter)
            || !valid_delimiter(self.frame_delimiter)
            || self.bar_delimiter == self.frame_delimiter
        {
            return Err(CavaError::InvalidDelimiters {
                bar: self.bar_delimiter,
                frame: self.frame_delimiter,
            });
        }
        if let Some(source) = self.input_source.as_deref() {
            if source.contains('\n') || source.contains('\r') {
                return Err(CavaError::InvalidInputSource(source.to_string()));
            }
        }
        Ok(())
    }

    pub fn render(&self) -> Result<String, CavaError> {
        self.validate()?;
        let mut input = String::new();
        if let Some(method) = self.input_method {
            input.push_str(&format!("method = {}\n", method.as_str()));
        }
        if let Some(source) = self.input_source.as_deref().map(str::trim) {
            if !source.is_empty() {
                input.push_str(&format!("source = {source}\n"));
            }
        }
        Ok(format!(
            "[general]\n\
             framerate = {framerate}\n\
             autosens = 1\n\
             sensitivity = 100\n\
             scaling = linear\n\
             bars = {bars}\n\
             lower_cutoff_freq = 50\n\
             higher_cutoff_freq = 10000\n\
             sleep_timer = 0\n\
             \n\
             [input]\n\
             {input}\
             \n\
             [output]\n\
             method = raw\n\
             data_format = ascii\n\
             ascii_max_range = {ascii_max_range}\n\
             bar_delimiter = {bar_delimiter}\n\
             frame_delimiter = {frame_delimiter}\n\
             raw_target = /dev/stdout\n\
             channels = mono\n\
             mono_option = average\n\
             \n\
             [smoothing]\n\
             monstercat = 0\n\
             waves = 0\n\
             noise_reduction = 77\n",
            framerate = self.framerate,
            bars = self.bars,
            ascii_max_range = self.ascii_max_range,
            bar_delimiter = self.bar_delimiter,
            frame_delimiter = self.frame_delimiter,
        ))
    }

    pub fn write_to(&self, path: &Path) -> Result<PathBuf, CavaError> {
        let rendered = self.render()?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, rendered)?;
        Ok(path.to_path_buf())
    }

    #[must_use]
    pub fn generated_config_path() -> PathBuf {
        let base = dirs::cache_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("babydra");
        base.join("cava.conf")
    }

    pub fn resolved_config_path(&self) -> Result<PathBuf, CavaError> {
        if let Some(path) = self.config_path.as_ref() {
            return Ok(path.clone());
        }
        self.write_to(&Self::generated_config_path())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CavaConfigBuilder {
    config: CavaConfig,
}

impl Default for CavaConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl CavaConfigBuilder {
    pub fn new() -> Self {
        Self {
            config: CavaConfig::default(),
        }
    }

    pub fn program(&mut self, program: impl Into<String>) -> &mut Self {
        self.config.program = program.into();
        self
    }

    pub fn bars(&mut self, bars: usize) -> &mut Self {
        self.config.bars = bars;
        self
    }

    pub fn framerate(&mut self, framerate: u32) -> &mut Self {
        self.config.framerate = framerate;
        self
    }

    pub fn ascii_max_range(&mut self, ascii_max_range: u32) -> &mut Self {
        self.config.ascii_max_range = ascii_max_range;
        self
    }

    pub fn input_method(&mut self, input_method: Option<CavaInputMethod>) -> &mut Self {
        self.config.input_method = input_method;
        self
    }

    pub fn input_source(&mut self, input_source: Option<String>) -> &mut Self {
        self.config.input_source = input_source;
        self
    }

    pub fn config_path(&mut self, config_path: Option<PathBuf>) -> &mut Self {
        self.config.config_path = config_path;
        self
    }

    pub fn bar_delimiter(&mut self, bar_delimiter: u8) -> &mut Self {
        self.config.bar_delimiter = bar_delimiter;
        self
    }

    pub fn frame_delimiter(&mut self, frame_delimiter: u8) -> &mut Self {
        self.config.frame_delimiter = frame_delimiter;
        self
    }

    pub fn build(&self) -> Result<CavaConfig, CavaError> {
        self.config.validate()?;
        Ok(self.config.clone())
    }
}

fn valid_delimiter(delimiter: u8) -> bool {
    delimiter.is_ascii() && !delimiter.is_ascii_digit() && delimiter != b'-' && delimiter != b'.'
}
