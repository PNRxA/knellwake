//! Writing to a connection the other side has closed must be an error, not the end of the game.
//!
//! On Linux such a write is answered with SIGPIPE, which ends a program that has not said
//! otherwise. Rust programs do; a library that Godot loads can't, so its threads that write to
//! sockets block the signal for themselves.

/// For the thread that calls it: the first thing in every thread with sockets.
#[cfg(unix)]
#[allow(unsafe_code)]
pub fn block() {
    // SAFETY: `sigemptyset` makes `set` a valid set before anything reads it; the mask of this
    // thread alone is changed.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGPIPE);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

/// Windows has no such signal.
#[cfg(not(unix))]
pub fn block() {}

#[cfg(all(test, unix))]
mod tests {
    use std::io::{ErrorKind, IoSlice, Write};
    use std::os::unix::net::UnixStream;

    /// Without `block` this ends the test program itself.
    #[test]
    #[allow(unsafe_code)]
    fn a_closed_connection_is_an_error() {
        // As in Godot: a Rust program has chosen "ignore" before its first line.
        // SAFETY: one of the two fixed dispositions; no handler of ours ever runs.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
        super::block();
        let (mut here, there) = UnixStream::pair().unwrap();
        drop(there);
        let e = here
            .write_vectored(&[IoSlice::new(b"a"), IoSlice::new(b"b")])
            .unwrap_err();
        assert_eq!(e.kind(), ErrorKind::BrokenPipe);
    }
}
