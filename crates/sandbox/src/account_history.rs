//! Explicitly remembered account names only; passwords never enter this format.
use crate::assets::Result;
use std::{fs, path::Path};
pub fn read(path: &Path) -> Result<Vec<String>> {
    let data = match fs::metadata(path) {
        Ok(meta) if meta.len() <= 16 * 1024 => fs::read(path)?,
        Ok(_) => return Err("Account history exceeds size limit".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let names: Vec<String> = serde_json::from_slice(&data)?;
    validate(&names)?;
    Ok(names)
}
fn validate(names: &[String]) -> Result<()> {
    if names.len() > 10
        || names.iter().enumerate().any(|(i, n)| {
            n.is_empty()
                || n.trim() != n
                || n.chars().count() > 15
                || n.chars().any(char::is_control)
                || names[..i].iter().any(|old| old.eq_ignore_ascii_case(n))
        })
    {
        return Err("Invalid account history".into());
    }
    Ok(())
}
pub fn write(path: &Path, names: &[String]) -> Result<()> {
    validate(names)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        fs::write(&temporary, serde_json::to_vec_pretty(names)?)?;
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_history_is_rejected() {
        for names in [
            vec![" ".into()],
            vec!["A".into(), "a".into()],
            vec!["A\n".into()],
            vec!["abcdefghijklmnop".into()],
            vec!["A".into(); 11],
        ] {
            assert!(validate(&names).is_err())
        }
    }
    #[test]
    fn history_roundtrip_and_replace() {
        let dir = std::env::temp_dir().join(format!("account-history-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history.json");
        write(&path, &["Test".into()]).unwrap();
        assert_eq!(read(&path).unwrap(), vec!["Test"]);
        write(&path, &["Another".into()]).unwrap();
        assert_eq!(read(&path).unwrap(), vec!["Another"]);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
