//! Where each size row's site ends in the fact model (§FS-list.3.4.span): read off the
//! authored facts and the input bytes, never off a run (§REQ-one-answer.proof.evidence.closed).
//! The authored `body` and section `end` facts name the last line `show` keeps, so a
//! Markdown span is extended over the blank lines after it from the bytes.

use super::{Model, blank};

impl Model {
    /// §FS-list.3.4.span: the last line of declaration `d`'s site, read off the
    /// authored facts and the input bytes, never off a run: a JSON member's slice,
    /// an E2E case's line 1, a broken stub's one line, otherwise its authored body end.
    pub fn decl_end(&self, d: usize) -> usize {
        let decl = &self.decls[d];
        if let Some(slice) = decl.facts["slice"].as_str() {
            return decl.line + slice.matches('\n').count();
        }
        match decl.facts["body"][1].as_u64() {
            Some(last) => self.through_blanks(&decl.file, (last as usize).max(decl.line)),
            None => decl.line,
        }
    }

    /// §FS-list.3.4.span: the last line of section `s`'s site: a value element's
    /// slice, a front-matter coordinate's authored slice end, otherwise its authored end.
    pub fn section_end(&self, s: usize) -> usize {
        let section = &self.sections[s];
        match section.facts["slice"].as_str() {
            Some(slice) => section.line + slice.matches('\n').count(),
            None if section.front_matter => section.end,
            None => self.through_blanks(&section.file, section.end.max(section.line)),
        }
    }

    /// An authored end names the last line `show` keeps, which trims blanks; a Markdown
    /// span also holds the blank lines after it, up to the heading that ends it or the
    /// end of the file (§FS-list.3.4.span). A comment block ends at its own last line.
    fn through_blanks(&self, file: &str, last: usize) -> usize {
        let Some(text) = self.files.get(file).filter(|_| Model::markdown(file)) else {
            return last;
        };
        let lines: Vec<&str> = text.lines().collect();
        let mut end = last;
        while lines.get(end).is_some_and(|line| blank(line)) {
            end += 1;
        }
        end
    }
}
