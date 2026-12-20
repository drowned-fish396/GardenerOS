#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

static mut DATA: [u8; 8192] = [0; 8192];

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Memory test start!");

    let ptr = core::ptr::addr_of_mut!(DATA) as *mut u8;

    println!("Memory address: {:#x}", ptr as usize);

    unsafe {
        for i in 0..8192 {
            ptr.add(i).write_volatile((i % 251) as u8);
        }

        for i in 0..8192 {
            assert_eq!(ptr.add(i).read_volatile(), (i % 251) as u8);
        }
    }

    println!("Memory test passed!");

    0
}

