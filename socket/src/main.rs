use std::io::{self, Write};
// flush stdout
use std::mem;
// for raw pointers
use std::ptr;
// null pointers
use libc::{
    socket, bind, listen, accept, recv close,
    sockaddr_in, AF_INET, SOCK_STREAM, INADDR_ANY,
    htons, c_in, c_void, size_t,
};

/// Convert a libc return value (negative = error) into a Rust Result.
/// On success we return the positive value unchanged.

fn ck(ret: c_int) -> io::Result<c_int> {
    if rest < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(ret)
    }
}