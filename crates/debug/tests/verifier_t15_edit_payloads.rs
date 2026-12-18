//! S15 — the edit payloads are built once, in the shared controller.
//!
//! The TUI and the GUI both open the edit prompt through the controller's
//! builders: a register, a flag and a byte are built there and nowhere
//! else.

use emo8067_core::regs::Seg;
use emo8067_debug::debugger::Debugger;
use emo8067_debug::panels::{Edit, Flag, Register};

#[test]
fn the_controller_builds_every_edit_payload() {
    let mut debugger = Debugger::new();
    debugger.cpu.regs.set_segment(Seg::Ds, 0x2000);
    debugger.ui.memory_at = 0x1234;

    assert_eq!(
        debugger.register_edit(3),
        Some(Edit::Register {
            register: Register::ALL[3],
            text: String::new(),
        })
    );
    assert_eq!(
        debugger.flag_edit(4),
        Some(Edit::Flag {
            flag: Flag::ALL[4],
            text: String::new(),
        })
    );
    assert_eq!(
        debugger.byte_edit(),
        Edit::Byte {
            segment: 0x2000,
            offset: 0x1234,
            text: String::new(),
        }
    );
    assert_eq!(debugger.register_edit(Register::ALL.len()), None);
    assert_eq!(debugger.flag_edit(Flag::ALL.len()), None);
}
