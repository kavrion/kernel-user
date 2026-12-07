//! Raw syscall entry points and thin safe wrappers.
//!
//! On `x86_64-unknown-none` the wrappers issue `syscall` with the Linux
//! register convention (`rax` number; `rdi`, `rsi`, `rdx`, `r10`, `r8`, `r9`
//! arguments; `rax` result). On any other target (host tests, CI) they are
//! stubs that return `-ENOSYS`, so userland code and tests link everywhere.
//!
//! This module is the only place in `kernel-user` allowed to contain `unsafe`.

use kernel_abi::Errno;
use kernel_abi::syscall::nr;
use kernel_abi::types::{STDERR_FILENO, STDOUT_FILENO};

/// Result returned by a syscall: a non-negative value or an errno.
pub type Sysresult<T = usize> = kernel_abi::Result<T>;

/// `-ENOSYS`, returned by the host stubs.
pub const ENOSYS: i64 = Errno::ENOSYS.as_i64();

/// Convert a raw syscall return value into a [`Sysresult`].
pub fn check_result(raw: i64) -> Sysresult<usize> {
    if raw >= 0 {
        return Ok(raw as usize);
    }
    match errno_from(raw) {
        Some(errno) => Err(errno),
        None => Err(Errno::EIO),
    }
}

fn errno_from(raw: i64) -> Option<Errno> {
    let code = u32::try_from(raw.unsigned_abs()).ok()?;
    let code = i32::try_from(code).ok()?;
    Errno::from_i32(code)
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall0(number: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: `syscall` follows the x86_64 Linux ABI; the number is passed in
    // `rax`, no pointer arguments are used, and `rcx`/`r11` are declared
    // clobbered because the instruction overwrites them.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall1(number: u64, a1: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: as `syscall0`, with one argument in `rdi`; the argument is a
    // scalar chosen by the caller under the wrapper contract.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") a1,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall2(number: u64, a1: u64, a2: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: as `syscall0`, with arguments in `rdi` and `rsi`.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") a1,
            in("rsi") a2,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall3(number: u64, a1: u64, a2: u64, a3: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: as `syscall0`, with arguments in `rdi`, `rsi` and `rdx`.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall4(number: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: as `syscall0`, with the fourth argument in `r10` per the ABI.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall5(number: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: as `syscall0`, with the fifth argument in `r8` per the ABI.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            in("r8") a5,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall6(number: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> i64 {
    let number = number as i64;
    let result: i64;
    // SAFETY: as `syscall0`, with all six arguments in the ABI registers;
    // `r9` is last and no flags are assumed preserved.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            in("r8") a5,
            in("r9") a6,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall0(_number: u64) -> i64 {
    ENOSYS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall1(_number: u64, _a1: u64) -> i64 {
    ENOSYS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall2(_number: u64, _a1: u64, _a2: u64) -> i64 {
    ENOSYS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall3(_number: u64, _a1: u64, _a2: u64, _a3: u64) -> i64 {
    ENOSYS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall4(_number: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64) -> i64 {
    ENOSYS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall5(_number: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64, _a5: u64) -> i64 {
    ENOSYS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall6(_number: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64, _a5: u64, _a6: u64) -> i64 {
    ENOSYS
}

/// `write(2)` wrapper.
pub fn write(fd: i32, bytes: &[u8]) -> Sysresult<usize> {
    let raw = syscall3(
        nr::WRITE,
        fd as i64 as u64,
        bytes.as_ptr() as usize as u64,
        bytes.len() as u64,
    );
    check_result(raw)
}

/// `read(2)` wrapper.
pub fn read(fd: i32, bytes: &mut [u8]) -> Sysresult<usize> {
    let raw = syscall3(
        nr::READ,
        fd as i64 as u64,
        bytes.as_mut_ptr() as usize as u64,
        bytes.len() as u64,
    );
    check_result(raw)
}

/// `exit(2)` wrapper. Does not return.
pub fn exit(status: i32) -> ! {
    let _ = syscall1(nr::EXIT, status as i64 as u64);
    loop {
        core::hint::spin_loop();
    }
}

/// `sched_yield(2)` wrapper.
pub fn yield_now() -> Sysresult<()> {
    check_result(syscall0(nr::SCHED_YIELD)).map(|_| ())
}

/// `getpid(2)` wrapper.
pub fn getpid() -> Sysresult<i32> {
    let raw = syscall0(nr::GETPID);
    match check_result(raw) {
        Ok(value) => i32::try_from(value).map_err(|_| Errno::EIO),
        Err(errno) => Err(errno),
    }
}

/// Write all of `bytes` to standard output.
pub fn print_bytes(bytes: &[u8]) -> Sysresult<()> {
    write_all(STDOUT_FILENO, bytes)
}

/// Write all of `bytes` to standard error.
pub fn eprint_bytes(bytes: &[u8]) -> Sysresult<()> {
    write_all(STDERR_FILENO, bytes)
}

/// Write the whole buffer, retrying on partial writes.
pub fn write_all(fd: i32, mut bytes: &[u8]) -> Sysresult<()> {
    while !bytes.is_empty() {
        match write(fd, bytes) {
            Ok(0) => return Err(Errno::EIO),
            Ok(written) => bytes = &bytes[written..],
            Err(errno) => return Err(errno),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_stubs_return_enosys() {
        assert_eq!(syscall0(nr::READ), -38);
        assert_eq!(syscall1(nr::EXIT, 0), -38);
        assert_eq!(syscall2(nr::WRITE, 1, 0), -38);
        assert_eq!(syscall3(nr::WRITE, 1, 0, 0), -38);
        assert_eq!(syscall4(nr::PREAD64, 0, 0, 0, 0), -38);
        assert_eq!(syscall5(nr::PWRITE64, 0, 0, 0, 0, 0), -38);
        assert_eq!(syscall6(nr::SENDTO, 0, 0, 0, 0, 0, 0), -38);
    }

    #[test]
    fn wrappers_map_enosys() {
        assert_eq!(write(1, b"x"), Err(Errno::ENOSYS));
        let mut buf = [0u8; 4];
        assert_eq!(read(0, &mut buf), Err(Errno::ENOSYS));
        assert_eq!(yield_now(), Err(Errno::ENOSYS));
        assert_eq!(getpid(), Err(Errno::ENOSYS));
        assert_eq!(write_all(1, b"abc"), Err(Errno::ENOSYS));
    }

    #[test]
    fn check_result_decodes_errno() {
        assert_eq!(check_result(0), Ok(0));
        assert_eq!(check_result(42), Ok(42));
        assert_eq!(check_result(-2), Err(Errno::ENOENT));
        assert_eq!(check_result(-38), Err(Errno::ENOSYS));
        assert_eq!(check_result(-9999), Err(Errno::EIO));
    }
}
