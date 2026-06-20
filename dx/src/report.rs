use std::path::Path;

use anyhow::Result;

use crate::{clipboard, gitcli};

pub fn report(dir: &Path, results: &[(String, String)]) -> Result<()> {
    let mut short_shas = Vec::with_capacity(results.len());
    for (sha, _) in results {
        short_shas.push(gitcli::rev_parse_short(dir, sha)?);
    }

    for (short_sha, (_, root_subject)) in short_shas.iter().zip(results) {
        println!("{short_sha}  -> {root_subject}");
    }

    let clipboard_text = match short_shas.as_slice() {
        [only] => only.clone(),
        many => many.join(", "),
    };
    clipboard::copy_to_clipboard(&clipboard_text);

    Ok(())
}
