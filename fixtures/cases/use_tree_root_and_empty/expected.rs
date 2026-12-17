mod a;
mod z;

use std::io;

use crate::Item;

fn mixed_roots() {}

use std::{io::Read, path::Path};

use foo::{A, B};

fn same_category_roots() {}

use foo::{z::Z, {B, A}};
use bar::{B, A};

fn nested_anonymous_group() {}

use {};
use foo::{B, A};

fn empty_root() {}

use foo::{};
use bar::{B, A};

fn empty_group() {}

mod z;
use foo::{z::Z, a::{}, B};
mod a;

fn nested_empty_group() {}

use foo::{
    a::{A, B},
    z::Z,
};

fn visible_roots() {}

pub(crate) use std::io::{self as Io, Read, Write};

use lib::Other;
pub(crate) use lib::{Item, *};

pub(crate) use crate::Config;

fn protected_roots() {}

use z::Z;
use {bar::B, /* keep */ bar::A};
use a::A;

fn nested_root() {}

use z::Z;
use {bar::B, {bar::A}};
use a::A;

fn equal_root_names() {}

use foo::Thing as Z;
use r#foo::Thing as A;
