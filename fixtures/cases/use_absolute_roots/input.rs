use ::foo::B;
use foo::A;
use ::std::io;
use ::foo::A;
use foo::B;
use ::core::fmt;

fn separate_roots() {}

use ::foo::{B, A};
use bar::{B, A};

fn path_before_anchor() {}

pub use ::foo::Item as Absolute;
use foo::Item as Relative;

fn absolute_order() {}

use ::std::fmt;
use ::r#std::io;
use ::Zed::A;
use ::alpha::B;
use _local::C;
