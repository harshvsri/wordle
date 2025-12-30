#![allow(unused)]
macro_rules! mask {
    (G) => { $crate::Color::Green };
    (Y) => { $crate::Color::Yellow };
    (X) => { $crate::Color::Gray };
    ($($c:tt)+) => { [$(mask!($c)),+] };
}
