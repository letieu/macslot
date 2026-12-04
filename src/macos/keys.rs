#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceFlagsState(state_id: i32) -> u64;
}

const COMBINED_SESSION_STATE: i32 = 0;   // kCGEventSourceStateCombinedSessionState
const FLAG_ALT: u64 = 0x0008_0000;       // kCGEventFlagMaskAlternate (1 << 19)

pub fn alt_down() -> bool {
    unsafe { CGEventSourceFlagsState(COMBINED_SESSION_STATE) & FLAG_ALT != 0 }
}
