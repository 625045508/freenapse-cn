//! Throwaway probe: ask the connected mouse about every plausible button code so we can
//! see whether it has buttons the table does not list yet.

use freenapse::device::Mouse;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mouse = Mouse::open()?;
    let spec = mouse.spec();
    let profile = mouse.profile();
    println!("device: {} (0x{:04x}) profile {}", spec.name, spec.product_id, profile);
    println!("listed : {:?}", spec.buttons.iter().map(|b| (b.name, format!("{:#04x}", b.code))).collect::<Vec<_>>());

    for &hs in &[false, true] {
        println!("--- layer {} ---", if hs { "hypershift" } else { "normal" });
        for code in 0x01u8..=0x40 {
            match mouse.button(profile, code, hs) {
                Ok(f) => println!("{code:#04x}\t{f:?}"),
                Err(e) => {
                    let s = format!("{e}");
                    if !s.contains("拒绝") && !s.contains("不支持") {
                        println!("{code:#04x}\t<{s}>");
                    }
                }
            }
        }
    }
    Ok(())
}
