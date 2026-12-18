//! 源文件加载与缓存、行号列号换算
use rustc_hash::FxHashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId(pub u32);

#[derive(Debug)]
pub struct SourceFile {
    pub path: PathBuf,
    pub text: String,
    pub line_starts: Vec<usize>,
}

#[derive(Debug, Default)]
pub struct SourceMap {
    files: FxHashMap<FileId, SourceFile>,
    next_id: u32,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_file(&mut self, path: PathBuf, text: String) -> FileId {
        let mut line_starts = vec![0];
        for (idx, ch) in text.bytes().enumerate() {
            if ch == b'\n' {
                line_starts.push(idx + 1);
            }
        }
        let fid = FileId(self.next_id);
        self.next_id += 1;
        self.files.insert(
            fid,
            SourceFile {
                path,
                text,
                line_starts,
            },
        );
        fid
    }

    pub fn get(&self, fid: FileId) -> Option<&SourceFile> {
        self.files.get(&fid)
    }
}
