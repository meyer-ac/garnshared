#![warn(
    clippy::all,
    //clippy::restriction,
    clippy::pedantic,
    //clippy::nursery,
    //clippy::cargo
)]

#[cfg(not(target_pointer_width = "64"))]
compile_error!("this crate only supports 64-bit targets");

extern crate core;

cfg_if::cfg_if! {
    if #[cfg(not(cbindgen))] {
        pub mod ck {
            #![allow(non_upper_case_globals)]
            #![allow(non_camel_case_types)]
            #![allow(non_snake_case)]
            #![allow(clippy::pub_underscore_fields)]

            include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
        }

        pub mod error_types;
        pub mod welcome_protocol;
        pub mod environment_protocol;
        pub mod constants;
        pub mod message_parser;
        pub mod shareable_observable_buffer;
        pub mod resource_id;
    }
}

#[cfg(not(cbindgen))]
pub mod util;

pub mod observable_event;

cfg_if::cfg_if! {
    if #[cfg(target_os = "linux")] {
        pub mod linux;
    }
}