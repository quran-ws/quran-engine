//! What every module shares: the panic guard, the string and array helpers.

use std::cell::RefCell;

/// Run one entry point's body and turn a panic in the engine into the function's failure
/// value (0 or null) instead of aborting the host process, with the reason in
/// `qvp_last_error`. The C ABI is the boundary between a page file the host downloaded and the
/// app that renders it; a malformed file must never take the app down. On wasm32 there is no
/// unwinding, so a panic still traps there.
///
/// A signed result has no default: 0 means success for one function and failure for the next,
/// so each states its own with [`guard_or`]. `docs/reference/c-abi.md` lists them all, and
/// `panic_tests.rs` holds every entry to that list.
pub(crate) fn guard<T: FfiDefault>(body: impl FnOnce() -> T) -> T {
    guard_or(T::ffi_default(), body)
}

/// [`guard`] with the value the function's header documents as failure.
pub(crate) fn guard_or<T>(failure: T, body: impl FnOnce() -> T) -> T {
    caught(body).unwrap_or(failure)
}

/// The body's value, or `None` when the engine panicked in it.
pub(crate) fn caught<T>(body: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        #[cfg(test)]
        forced::before();
        let v = body();
        #[cfg(test)]
        forced::after();
        v
    }))
    .map_err(|why| {
        let why = why.downcast_ref::<&str>().copied().or_else(|| why.downcast_ref::<String>().map(String::as_str));
        failed(&format!("the engine panicked: {}", why.unwrap_or("no message")));
    })
    .ok()
}

/// A panic on demand, for the tests: at the start of the next guarded body on this thread, or at
/// its end, when the body has done its work.
#[cfg(test)]
pub(crate) mod forced {
    use std::cell::Cell;

    #[derive(Clone, Copy, PartialEq)]
    pub(crate) enum At {
        Never,
        Start,
        End,
    }
    thread_local!(static NEXT: Cell<At> = const { Cell::new(At::Never) });

    pub(crate) fn panic_at(at: At) {
        NEXT.set(at);
    }
    fn here(at: At) {
        if NEXT.get() == at {
            NEXT.set(At::Never);
            panic!("forced by a test");
        }
    }
    pub(crate) fn before() {
        here(At::Start);
    }
    pub(crate) fn after() {
        here(At::End);
    }
}

/// The value an entry point returns when the engine panicked, where its type settles it: null
/// for pointers, 0 for unsigned results and floats.
pub(crate) trait FfiDefault {
    fn ffi_default() -> Self;
}
impl FfiDefault for () {
    fn ffi_default() {}
}
impl FfiDefault for u8 {
    fn ffi_default() -> u8 {
        0
    }
}
impl FfiDefault for u32 {
    fn ffi_default() -> u32 {
        0
    }
}
impl FfiDefault for f32 {
    fn ffi_default() -> f32 {
        0.0
    }
}
impl<T> FfiDefault for *mut T {
    fn ffi_default() -> *mut T {
        std::ptr::null_mut()
    }
}
impl<T> FfiDefault for *const T {
    fn ffi_default() -> *const T {
        std::ptr::null()
    }
}

/// An option struct that a caller fills. Its first field, `struct_size`, is the `sizeof` of the
/// struct in the header the caller was built with, so a later engine can add a field at the end
/// and still serve that caller.
///
/// Every field of a struct that implements this is a number or a pointer, so all-zero bytes are
/// a valid value. A field added after 1.0 goes after the last field the struct has at 1.0, its
/// padding included, and its zero means the engine's default: the behaviour of before, except
/// where the field came with a new default ([`crate::QvpLayoutSpec`]'s `keep_surround`, 1.1).
///
/// # Safety
/// An implementor is `repr(C)`, starts with a `u32` and is valid as all-zero bytes.
pub(crate) unsafe trait Spec: Sized {
    /// The size of the struct at 1.0: no caller has a smaller one. It never changes.
    const MIN: usize;
}

/// The caller's struct as this engine knows it: the bytes the caller has, and zero in every
/// field added since its header. Bytes past the fields this engine knows are not read. `None`
/// for a null pointer or a `struct_size` below [`Spec::MIN`].
///
/// # Safety
/// `p` is null or points to `struct_size` readable bytes, aligned for `T`.
pub(crate) unsafe fn read_spec<T: Spec>(p: *const T) -> Option<T> {
    if p.is_null() {
        return None;
    }
    let size = p.cast::<u32>().read() as usize;
    if size < T::MIN {
        return None;
    }
    let mut out = std::mem::MaybeUninit::<T>::zeroed();
    std::ptr::copy_nonoverlapping(p.cast::<u8>(), out.as_mut_ptr().cast::<u8>(), size.min(std::mem::size_of::<T>()));
    Some(out.assume_init())
}

thread_local! {
    pub(crate) static STR_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    pub(crate) static LAYOUT_BUF: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    /// The boxes a per-frame getter builds before it copies them out: kept, so a frame
    /// allocates nothing.
    pub(crate) static BOX_BUF: RefCell<Vec<qvp_core::ViewBox>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    /// Why the last load on this thread failed, or the last panic; empty when there is neither.
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The handle of what a load answered, or null with the reason kept for `qvp_last_error`.
pub(crate) fn loaded<T, E: std::fmt::Display>(result: Result<T, E>) -> *mut T {
    match result {
        Ok(v) => Box::into_raw(Box::new(v)),
        Err(e) => {
            failed(&e.to_string());
            std::ptr::null_mut()
        }
    }
}
pub(crate) fn failed(why: &str) {
    LAST_ERROR.with(|e| why.clone_into(&mut e.borrow_mut()));
}
/// Every load starts here, so an older reason does not stand for this one.
pub(crate) fn loading() {
    failed("");
}

/// Why the last load on this thread failed, in English, or an empty string when it did not
/// fail. The loads are those of a page, an atlas, ornaments, a tajweed scheme, a passage and a
/// letter layer. A call that panicked leaves its reason here too, `the engine panicked: …`,
/// until the next load.
#[no_mangle]
pub unsafe extern "C" fn qvp_last_error(out: *mut QvpStr) {
    guard(|| {
        if !out.is_null() {
            LAST_ERROR.with(|e| out_str(out, &e.borrow()));
        }
    })
}

#[repr(C)]
pub struct QvpStr {
    pub ptr: *const u8,
    pub len: u32,
}

pub(crate) unsafe fn out_str(out: *mut QvpStr, s: &str) {
    STR_BUF.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.extend_from_slice(s.as_bytes());
        *out = QvpStr { ptr: b.as_ptr(), len: b.len() as u32 };
    });
}

pub(crate) unsafe fn in_str<'a>(ptr: *const u8, len: u32) -> &'a str {
    if ptr.is_null() || len == 0 {
        return "";
    }
    std::str::from_utf8(std::slice::from_raw_parts(ptr, len as usize)).unwrap_or("")
}

/// Copy up to `cap` items into `out` and return how many there are in all. Every array
/// output goes through here or through `fill_with`, so a short buffer gets a truncated copy
/// and the count to call again with.
pub(crate) unsafe fn fill<T: Copy>(out: *mut T, cap: u32, items: &[T]) -> u32 {
    if !out.is_null() && cap > 0 {
        let n = items.len().min(cap as usize);
        std::ptr::copy_nonoverlapping(items.as_ptr(), out, n);
    }
    items.len() as u32
}

/// `fill` for a getter that converts the core's items into C records: each record is written
/// straight into `out`, with no list in between, and the total is the iterator's length. A
/// record of fixed arrays casts `out` to a pointer to them, so `cap` counts records.
pub(crate) unsafe fn fill_with<T>(out: *mut T, cap: u32, records: impl ExactSizeIterator<Item = T>) -> u32 {
    let n = records.len();
    if !out.is_null() {
        for (i, record) in records.take(cap as usize).enumerate() {
            out.add(i).write(record);
        }
    }
    n as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_buffer_gets_a_truncated_copy_and_the_full_count() {
        let records = [[1u32, 2], [3, 4], [5, 6]];
        let mut out = [0u32; 4];
        let n = unsafe { fill(out.as_mut_ptr().cast::<[u32; 2]>(), 2, &records) };
        assert_eq!((n, out), (3, [1, 2, 3, 4]));
        assert_eq!(unsafe { fill(std::ptr::null_mut::<[u32; 2]>(), 0, &records) }, 3);
        let mut out = [0u32; 4];
        let n = unsafe { fill_with(out.as_mut_ptr().cast::<[u32; 2]>(), 2, records.iter().map(|r| [r[1], r[0]])) };
        assert_eq!((n, out), (3, [2, 1, 4, 3]));
        assert_eq!(unsafe { fill_with(std::ptr::null_mut::<[u32; 2]>(), 0, records.iter().copied()) }, 3);
    }
}

#[cfg(test)]
mod spec_tests {
    use super::*;

    /// A struct as a caller built against today's header has it.
    #[repr(C)]
    struct Old {
        struct_size: u32,
        width: f32,
        flag: u8,
        _pad: [u8; 3],
    }

    /// The same struct in a later engine, with a field added at the end.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct New {
        struct_size: u32,
        width: f32,
        flag: u8,
        _pad: [u8; 3],
        added: u32,
    }
    unsafe impl Spec for New {
        const MIN: usize = std::mem::size_of::<Old>();
    }

    #[test]
    fn an_older_caller_works_with_a_longer_struct() {
        // the caller's struct, with memory after it that is not its own
        #[repr(C)]
        struct Memory {
            spec: Old,
            after: u32,
        }
        let m = Memory {
            spec: Old { struct_size: std::mem::size_of::<Old>() as u32, width: 7.0, flag: 1, _pad: [0; 3] },
            after: 0xdead_beef,
        };
        let got = unsafe { read_spec((&raw const m).cast::<New>()) }.expect("an old struct is served");
        assert_eq!((got.width, got.flag, got.added), (7.0, 1, 0));
    }

    #[test]
    fn a_newer_caller_and_a_short_one() {
        let longer = [New { struct_size: 64, width: 2.0, flag: 0, _pad: [0; 3], added: 5 }; 4];
        let got = unsafe { read_spec(longer.as_ptr()) }.unwrap();
        assert_eq!((got.width, got.added), (2.0, 5));
        for short in [0, 4, std::mem::size_of::<Old>() as u32 - 1] {
            let spec = New { struct_size: short, width: 2.0, flag: 0, _pad: [0; 3], added: 0 };
            assert!(unsafe { read_spec(&spec) }.is_none(), "{short}");
        }
        assert!(unsafe { read_spec::<New>(std::ptr::null()) }.is_none());
    }
}
