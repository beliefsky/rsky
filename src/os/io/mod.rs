mod errno;
mod stdio;

pub use errno::{Errno, Result};
pub use stdio::Stdio;

pub(crate) mod sys {
    use crate::os::sys::io;

    pub(crate) use io::io_vec::IoVec;
}
