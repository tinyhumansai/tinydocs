//! A PDF's text layer, page by page.

use super::unreadable;
use crate::{Error, Result};

/// Extracts a PDF's text layer, one string per page, any of which may be
/// empty.
///
/// A scanned PDF has none: the file was read, it simply carries pictures of
/// words. That comes back as empty pages, and the converter reports it as a
/// document with no text rather than as a parse failure.
pub(super) fn extract(bytes: &[u8]) -> Result<Vec<String>> {
    // `pdf-extract` panics on some malformed documents rather than erroring.
    // Caught so one bad file is one refused document, not a crashed task.
    match std::panic::catch_unwind(|| pages(bytes)) {
        Ok(Ok(pages)) => Ok(pages),
        Ok(Err(Error::ExtractionFailed { detail })) => {
            Err(unreadable(&format!("the PDF could not be read: {detail}")))
        }
        Ok(Err(error)) => Err(error),
        Err(_) => Err(unreadable(
            "the PDF is malformed enough that the parser gave up on it",
        )),
    }
}

fn pages(bytes: &[u8]) -> Result<Vec<String>> {
    let document = crate::pdf::readable(bytes)?;
    let mut pages = Vec::new();
    for &number in document.get_pages().keys() {
        let mut text = String::new();
        let mut output = pdf_extract::PlainTextOutput::new(&mut text);
        if pdf_extract::output_doc_page(&document, &mut output, number).is_err() {
            break;
        }
        pages.push(text);
    }
    Ok(pages)
}
