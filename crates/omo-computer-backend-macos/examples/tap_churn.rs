//! tap_churn <times>: arms and drops the guard and the stop listener with no pause or a short one. Test branch only.
#[cfg(target_os = "macos")]
fn main() {
    use omo_computer_backend_macos::guard::MacInputGuard;
    use omo_computer_core::backend::input_guard::{GuardPolicy, InputGuard};
    let times: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(1);
    let mut armed = 0;
    for n in 0..times {
        let mut guard = MacInputGuard::open();
        if guard.arm(GuardPolicy { engine_tag: Some(1), hold: false }).is_ok() {
            armed += 1;
        }
        std::thread::sleep(std::time::Duration::from_micros((n * 37) % 900));
        let _ = guard.poll();
        let _ = guard.disarm();
        drop(guard);
    }
    println!("armed {armed} of {times}");
}
#[cfg(not(target_os = "macos"))]
fn main() {}
