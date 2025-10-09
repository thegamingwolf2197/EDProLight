use crate::game::file::Status;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum Event {
    NewJournalFile(PathBuf), // a new/rotated journal file appeared
    JournalWrite,            // the current journal file was written to
    AnimationTick,
    StatusUpdate(Status),
    Exit,
}
