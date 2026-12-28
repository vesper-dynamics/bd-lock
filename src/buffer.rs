//! Owned, bounded anonymous SHM buffer; no user filesystem access.
use rustix::fs::{MemfdFlags, memfd_create};
use std::{fs::File, io::Write, os::fd::AsFd};
use wayland_client::{
    QueueHandle,
    protocol::{wl_buffer, wl_shm},
};

pub(crate) fn fixture(
    shm: &wl_shm::WlShm,
    width: u32,
    height: u32,
    qh: &QueueHandle<crate::protocol::Probe>,
) -> Result<wl_buffer::WlBuffer, Box<dyn std::error::Error>> {
    let total = byte_count(width, height).ok_or("Lock probe dimensions exceed 64 MiB")?;
    let mut file = File::from(memfd_create(
        "bd-lock-protocol-fixture",
        MemfdFlags::CLOEXEC,
    )?);
    file.set_len(total as u64)?;
    // Blue test card, not a credential prompt. Opaque XRGB8888 pixels.
    let mut row = Vec::with_capacity(width as usize * 4);
    for y in 0..height {
        row.clear();
        for x in 0..width {
            let marker = x.abs_diff(width / 2) < 48 && y.abs_diff(height / 2) < 48;
            let pixel: u32 = if marker { 0xffd6b4fc } else { 0xff241d38 };
            row.extend_from_slice(&pixel.to_ne_bytes());
        }
        file.write_all(&row)?;
    }
    let pool = shm.create_pool(file.as_fd(), total as i32, qh, ());
    let buffer = pool.create_buffer(
        0,
        width as i32,
        height as i32,
        width as i32 * 4,
        wl_shm::Format::Xrgb8888,
        qh,
        (),
    );
    pool.destroy();
    Ok(buffer)
}
fn byte_count(w: u32, h: u32) -> Option<usize> {
    let bytes = usize::try_from(w)
        .ok()?
        .checked_mul(usize::try_from(h).ok()?)?
        .checked_mul(4)?;
    (w > 0 && h > 0 && bytes <= 64 * 1024 * 1024).then_some(bytes)
}
#[test]
fn bounded() {
    assert_eq!(byte_count(1280, 800), Some(4_096_000));
    assert_eq!(byte_count(0, 12), None);
    assert_eq!(byte_count(u32::MAX, u32::MAX), None);
}
