//! Safe stdout/stderr helpers built on [`crate::rt`].
//!
//! All functions take slices or `fmt::Arguments`; no raw pointers cross this
//! module and no `unsafe` is needed.

use core::fmt::{self, Write as _};

use kernel_abi::types::{STDERR_FILENO, STDOUT_FILENO};

use crate::rt::{self, Sysresult};

/// Write all bytes to stdout.
pub fn stdout_write(bytes: &[u8]) -> Sysresult<()> {
    rt::write_all(STDOUT_FILENO, bytes)
}

/// Write all bytes to stderr.
pub fn stderr_write(bytes: &[u8]) -> Sysresult<()> {
    rt::write_all(STDERR_FILENO, bytes)
}

/// Write all bytes to `fd`.
pub fn write_all(fd: i32, bytes: &[u8]) -> Sysresult<()> {
    rt::write_all(fd, bytes)
}

/// A `core::fmt::Write` adapter over a file descriptor.
pub struct FdWriter {
    fd: i32,
}

impl FdWriter {
    /// Wrap `fd`.
    pub const fn new(fd: i32) -> Self {
        Self { fd }
    }

    /// The wrapped descriptor.
    pub const fn fd(&self) -> i32 {
        self.fd
    }
}

impl fmt::Write for FdWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        match rt::write_all(self.fd, s.as_bytes()) {
            Ok(()) => Ok(()),
            Err(_) => Err(fmt::Error),
        }
    }
}

/// Format and write to stdout, ignoring I/O errors.
pub fn print(args: fmt::Arguments<'_>) {
    let mut writer = FdWriter::new(STDOUT_FILENO);
    let _ = writer.write_fmt(args);
}

/// Format and write to stderr, ignoring I/O errors.
pub fn eprint(args: fmt::Arguments<'_>) {
    let mut writer = FdWriter::new(STDERR_FILENO);
    let _ = writer.write_fmt(args);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_abi::Errno;

    #[test]
    fn host_writes_report_enosys() {
        assert_eq!(stdout_write(b"hello"), Err(Errno::ENOSYS));
        assert_eq!(stderr_write(b"hello"), Err(Errno::ENOSYS));
        assert_eq!(write_all(7, b"hello"), Err(Errno::ENOSYS));
    }

    #[test]
    fn fd_writer_formats_through_syscall_stub() {
        use core::fmt::Write as _;

        let mut writer = FdWriter::new(STDOUT_FILENO);
        assert_eq!(writer.fd(), STDOUT_FILENO);
        assert!(writer.write_str("x").is_err());
        // `print`/`eprint` must not panic when the syscall fails.
        print(format_args!("{}", 42));
        eprint(format_args!("{}", 42));
    }
}
