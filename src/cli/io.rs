//! JSON in and out. No finance assumptions live in the transport.
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use simtick::{Error, Result};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

pub(super) fn disk(path: &Path, e: io::Error) -> Error {
    let mut error = Error::new(
        "io",
        path.display().to_string(),
        e.to_string(),
        "Check --project, file path, storage space and access. Use history to locate a saved run",
    );
    error.retryable = matches!(
        e.kind(),
        io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    );
    error
}

pub(super) fn parse<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let mut reader = serde_json::Deserializer::from_slice(bytes);
    let value = serde_path_to_error::deserialize(&mut reader).map_err(|e| {
        let message = e.inner().to_string();
        let mut field = e.path().to_string();
        if let Some(key) = message
            .strip_prefix("missing field `")
            .and_then(|s| s.split('`').next())
        {
            field = if field == "." {
                key.into()
            } else {
                format!("{field}.{key}")
            };
        }
        Error::new(
            "invalid_json",
            field,
            message,
            "Compare the field with simtick schema and simtick example",
        )
    })?;
    reader.end().map_err(|e| {
        Error::new(
            "invalid_json",
            "input",
            e.to_string(),
            "Provide a single JSON object",
        )
    })?;
    Ok(value)
}

pub(super) fn load<T: DeserializeOwned>(path: &Path) -> Result<T> {
    parse(&fs::read(path).map_err(|e| disk(path, e))?)
}

pub(super) fn input<T: DeserializeOwned>(path: &Path) -> Result<T> {
    parse(&input_bytes(path)?)
}

pub(super) fn input_bytes(path: &Path) -> Result<Vec<u8>> {
    let source: Box<dyn Read> = if path == Path::new("-") {
        Box::new(io::stdin())
    } else {
        Box::new(fs::File::open(path).map_err(|e| disk(path, e))?)
    };
    const LIMIT: u64 = 8 * 1024 * 1024;
    let mut buf = Vec::new();
    source
        .take(LIMIT + 1)
        .read_to_end(&mut buf)
        .map_err(|e| disk(path, e))?;
    if buf.len() as u64 > LIMIT {
        return Err(Error::new(
            "input_size",
            "input",
            "Input exceeds 8 MiB",
            "Reduce the number of companies, seeds or assumptions",
        ));
    }
    Ok(buf)
}

pub(super) fn encode(value: &impl Serialize) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|e| {
        Error::new(
            "serialize",
            "result",
            e.to_string(),
            "Report the failing command and input",
        )
    })
}
pub(super) fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

pub(super) fn save(path: &Path, value: &impl Serialize) -> Result<()> {
    fs::write(path, encode(value)?).map_err(|e| disk(path, e))
}

pub(super) fn stamp() -> Result<String> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| Error::new("clock", "system", e.to_string(), "Correct the local clock"))?;
    Ok(format!("{:020}-{}", t.as_nanos(), std::process::id()))
}

pub(super) fn line(value: &impl Serialize) -> Result<Vec<u8>> {
    let mut bytes = encode(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}
