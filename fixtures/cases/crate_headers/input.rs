#![no_std]
#![no_main]
#![recursion_limit = "128"]
#![type_length_limit = "1024"]

use core::mem;
use core::fmt;

mod nested {
    #![no_std]
    use core::mem;
    use core::fmt;
}
