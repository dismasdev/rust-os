#![no_std] // no link to the standard library as it is specific to the host os

#![no_main] // disable all rust level entry points
use core::panic::PanicInfo;

mod vga_buffer;

//this function is called on panic
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}",info);
    loop {}
}



// dont mangle the name of this function.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    
    println!("Hello world{}","!"); 
    loop {
        
    }
}
