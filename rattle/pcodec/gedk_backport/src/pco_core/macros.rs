//! Pure-Rust replacement for `dtype_dispatch::build_dtype_macros!` (no external proc-macro crate).
//! Covers all native numeric types used by `pco` v1.1.0 (`f32`, `f64`, `i8`-`i64`, `u8`-`u64`),
//! omitting only the external-crate `half::f16` variant.

#![allow(clippy::single_component_path_imports)]

macro_rules! define_number_enum {
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident = $disc:ident
  ) => {
    $(#[$meta])*
    $vis enum $name {
      F32 = f32::$disc,
      F64 = f64::$disc,
      I8 = i8::$disc,
      I16 = i16::$disc,
      I32 = i32::$disc,
      I64 = i64::$disc,
      U8 = u8::$disc,
      U16 = u16::$disc,
      U32 = u32::$disc,
      U64 = u64::$disc,
    }

    impl $name {
      pub fn new<T: Number>() -> Self {
        match T::$disc {
          f32::$disc => Self::F32,
          f64::$disc => Self::F64,
          i8::$disc => Self::I8,
          i16::$disc => Self::I16,
          i32::$disc => Self::I32,
          i64::$disc => Self::I64,
          u8::$disc => Self::U8,
          u16::$disc => Self::U16,
          u32::$disc => Self::U32,
          u64::$disc => Self::U64,
          _ => unreachable!("unknown number discriminant"),
        }
      }

      pub fn from_discriminant(disc: u8) -> Option<Self> {
        match disc {
          f32::$disc => Some(Self::F32),
          f64::$disc => Some(Self::F64),
          i8::$disc => Some(Self::I8),
          i16::$disc => Some(Self::I16),
          i32::$disc => Some(Self::I32),
          i64::$disc => Some(Self::I64),
          u8::$disc => Some(Self::U8),
          u16::$disc => Some(Self::U16),
          u32::$disc => Some(Self::U32),
          u64::$disc => Some(Self::U64),
          _ => None,
        }
      }
    }
  };
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident ($($prefix:tt)*)
  ) => {
    define_number_enum!(@inner [$(#[$meta])*] $vis $name [$($prefix)*]);
  };
  (@inner [$(#[$meta:meta])*] $vis:vis $name:ident [&mut $inner:ident]) => {
    $(#[$meta])*
    $vis enum $name<'a> {
      F32(&'a mut $inner<f32>),
      F64(&'a mut $inner<f64>),
      I8(&'a mut $inner<i8>),
      I16(&'a mut $inner<i16>),
      I32(&'a mut $inner<i32>),
      I64(&'a mut $inner<i64>),
      U8(&'a mut $inner<u8>),
      U16(&'a mut $inner<u16>),
      U32(&'a mut $inner<u32>),
      U64(&'a mut $inner<u64>),
    }

    impl<'a> $name<'a> {
      #[allow(dead_code)]
      pub fn new<T: Number>(val: &'a mut $inner<T>) -> Self {
        let tid = std::any::TypeId::of::<T>();
        unsafe {
          if tid == std::any::TypeId::of::<f32>() {
            Self::F32(&mut *(val as *mut $inner<T> as *mut $inner<f32>))
          } else if tid == std::any::TypeId::of::<f64>() {
            Self::F64(&mut *(val as *mut $inner<T> as *mut $inner<f64>))
          } else if tid == std::any::TypeId::of::<i8>() {
            Self::I8(&mut *(val as *mut $inner<T> as *mut $inner<i8>))
          } else if tid == std::any::TypeId::of::<i16>() {
            Self::I16(&mut *(val as *mut $inner<T> as *mut $inner<i16>))
          } else if tid == std::any::TypeId::of::<i32>() {
            Self::I32(&mut *(val as *mut $inner<T> as *mut $inner<i32>))
          } else if tid == std::any::TypeId::of::<i64>() {
            Self::I64(&mut *(val as *mut $inner<T> as *mut $inner<i64>))
          } else if tid == std::any::TypeId::of::<u8>() {
            Self::U8(&mut *(val as *mut $inner<T> as *mut $inner<u8>))
          } else if tid == std::any::TypeId::of::<u16>() {
            Self::U16(&mut *(val as *mut $inner<T> as *mut $inner<u16>))
          } else if tid == std::any::TypeId::of::<u32>() {
            Self::U32(&mut *(val as *mut $inner<T> as *mut $inner<u32>))
          } else if tid == std::any::TypeId::of::<u64>() {
            Self::U64(&mut *(val as *mut $inner<T> as *mut $inner<u64>))
          } else {
            unreachable!("unknown number type")
          }
        }
      }
    }
  };
  (@inner [$(#[$meta:meta])*] $vis:vis $name:ident [&$inner:ident]) => {
    $(#[$meta])*
    $vis enum $name<'a> {
      F32(&'a $inner<f32>),
      F64(&'a $inner<f64>),
      I8(&'a $inner<i8>),
      I16(&'a $inner<i16>),
      I32(&'a $inner<i32>),
      I64(&'a $inner<i64>),
      U8(&'a $inner<u8>),
      U16(&'a $inner<u16>),
      U32(&'a $inner<u32>),
      U64(&'a $inner<u64>),
    }

    impl<'a> $name<'a> {
      pub fn new<T: Number>(val: &'a $inner<T>) -> Self {
        // Safe cast dispatched on static TypeId.
        let tid = std::any::TypeId::of::<T>();
        unsafe {
          if tid == std::any::TypeId::of::<f32>() {
            Self::F32(&*(val as *const $inner<T> as *const $inner<f32>))
          } else if tid == std::any::TypeId::of::<f64>() {
            Self::F64(&*(val as *const $inner<T> as *const $inner<f64>))
          } else if tid == std::any::TypeId::of::<i8>() {
            Self::I8(&*(val as *const $inner<T> as *const $inner<i8>))
          } else if tid == std::any::TypeId::of::<i16>() {
            Self::I16(&*(val as *const $inner<T> as *const $inner<i16>))
          } else if tid == std::any::TypeId::of::<i32>() {
            Self::I32(&*(val as *const $inner<T> as *const $inner<i32>))
          } else if tid == std::any::TypeId::of::<i64>() {
            Self::I64(&*(val as *const $inner<T> as *const $inner<i64>))
          } else if tid == std::any::TypeId::of::<u8>() {
            Self::U8(&*(val as *const $inner<T> as *const $inner<u8>))
          } else if tid == std::any::TypeId::of::<u16>() {
            Self::U16(&*(val as *const $inner<T> as *const $inner<u16>))
          } else if tid == std::any::TypeId::of::<u32>() {
            Self::U32(&*(val as *const $inner<T> as *const $inner<u32>))
          } else if tid == std::any::TypeId::of::<u64>() {
            Self::U64(&*(val as *const $inner<T> as *const $inner<u64>))
          } else {
            unreachable!("unknown number type")
          }
        }
      }
    }
  };
}

macro_rules! match_number_enum {
    (
    $val:expr,
    $enum_name:ident < $t:ident > ( $inner:pat ) => $body:expr $(,)?
  ) => {
        match $val {
            $enum_name::F32($inner) => {
                type $t = f32;
                $body
            }
            $enum_name::F64($inner) => {
                type $t = f64;
                $body
            }
            $enum_name::I8($inner) => {
                type $t = i8;
                $body
            }
            $enum_name::I16($inner) => {
                type $t = i16;
                $body
            }
            $enum_name::I32($inner) => {
                type $t = i32;
                $body
            }
            $enum_name::I64($inner) => {
                type $t = i64;
                $body
            }
            $enum_name::U8($inner) => {
                type $t = u8;
                $body
            }
            $enum_name::U16($inner) => {
                type $t = u16;
                $body
            }
            $enum_name::U32($inner) => {
                type $t = u32;
                $body
            }
            $enum_name::U64($inner) => {
                type $t = u64;
                $body
            }
        }
    };
    (
    $val:expr,
    $enum_name:ident < $t:ident > => $body:expr $(,)?
  ) => {
        match $val {
            $enum_name::F32 => {
                type $t = f32;
                $body
            }
            $enum_name::F64 => {
                type $t = f64;
                $body
            }
            $enum_name::I8 => {
                type $t = i8;
                $body
            }
            $enum_name::I16 => {
                type $t = i16;
                $body
            }
            $enum_name::I32 => {
                type $t = i32;
                $body
            }
            $enum_name::I64 => {
                type $t = i64;
                $body
            }
            $enum_name::U8 => {
                type $t = u8;
                $body
            }
            $enum_name::U16 => {
                type $t = u16;
                $body
            }
            $enum_name::U32 => {
                type $t = u32;
                $body
            }
            $enum_name::U64 => {
                type $t = u64;
                $body
            }
        }
    };
}

macro_rules! define_latent_enum {
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident
  ) => {
    $(#[$meta])*
    $vis enum $name {
      U8,
      U16,
      U32,
      U64,
    }

    impl $name {
      pub fn new<L: Latent>() -> Self {
        let tid = std::any::TypeId::of::<L>();
        if tid == std::any::TypeId::of::<u8>() {
          Self::U8
        } else if tid == std::any::TypeId::of::<u16>() {
          Self::U16
        } else if tid == std::any::TypeId::of::<u32>() {
          Self::U32
        } else if tid == std::any::TypeId::of::<u64>() {
          Self::U64
        } else {
          unreachable!("unknown latent type")
        }
      }
    }
  };
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident (&$inner:ident)
  ) => {
    $(#[$meta])*
    $vis enum $name<'a> {
      U8(&'a $inner<u8>),
      U16(&'a $inner<u16>),
      U32(&'a $inner<u32>),
      U64(&'a $inner<u64>),
    }

    impl<'a> $name<'a> {
      pub fn new<L: Latent>(val: &'a $inner<L>) -> Self {
        let tid = std::any::TypeId::of::<L>();
        unsafe {
          if tid == std::any::TypeId::of::<u8>() {
            Self::U8(&*(val as *const $inner<L> as *const $inner<u8>))
          } else if tid == std::any::TypeId::of::<u16>() {
            Self::U16(&*(val as *const $inner<L> as *const $inner<u16>))
          } else if tid == std::any::TypeId::of::<u32>() {
            Self::U32(&*(val as *const $inner<L> as *const $inner<u32>))
          } else if tid == std::any::TypeId::of::<u64>() {
            Self::U64(&*(val as *const $inner<L> as *const $inner<u64>))
          } else {
            unreachable!("unknown latent type")
          }
        }
      }

      #[allow(dead_code)]
      pub fn downcast<L: Latent>(self) -> Option<&'a $inner<L>> {
        let tid = std::any::TypeId::of::<L>();
        unsafe {
          match self {
            Self::U8(v) if tid == std::any::TypeId::of::<u8>() => {
              Some(&*(v as *const $inner<u8> as *const $inner<L>))
            }
            Self::U16(v) if tid == std::any::TypeId::of::<u16>() => {
              Some(&*(v as *const $inner<u16> as *const $inner<L>))
            }
            Self::U32(v) if tid == std::any::TypeId::of::<u32>() => {
              Some(&*(v as *const $inner<u32> as *const $inner<L>))
            }
            Self::U64(v) if tid == std::any::TypeId::of::<u64>() => {
              Some(&*(v as *const $inner<u64> as *const $inner<L>))
            }
            _ => None,
          }
        }
      }
    }
  };
  (
    $(#[$meta:meta])*
    $vis:vis $name:ident ($inner:ident)
  ) => {
    $(#[$meta])*
    $vis enum $name {
      U8($inner<u8>),
      U16($inner<u16>),
      U32($inner<u32>),
      U64($inner<u64>),
    }

    impl $name {
      pub fn new<L: Latent>(val: $inner<L>) -> Self {
        let tid = std::any::TypeId::of::<L>();
        unsafe {
          let val = std::mem::ManuallyDrop::new(val);
          if tid == std::any::TypeId::of::<u8>() {
            Self::U8(std::ptr::read(&*val as *const $inner<L> as *const $inner<u8>))
          } else if tid == std::any::TypeId::of::<u16>() {
            Self::U16(std::ptr::read(&*val as *const $inner<L> as *const $inner<u16>))
          } else if tid == std::any::TypeId::of::<u32>() {
            Self::U32(std::ptr::read(&*val as *const $inner<L> as *const $inner<u32>))
          } else if tid == std::any::TypeId::of::<u64>() {
            Self::U64(std::ptr::read(&*val as *const $inner<L> as *const $inner<u64>))
          } else {
            let _ = std::mem::ManuallyDrop::into_inner(val);
            unreachable!("unknown latent type")
          }
        }
      }

      #[allow(dead_code)]
      pub fn downcast<L: Latent>(self) -> Option<$inner<L>> {
        let tid = std::any::TypeId::of::<L>();
        unsafe {
          match self {
            Self::U8(v) if tid == std::any::TypeId::of::<u8>() => {
              let v = std::mem::ManuallyDrop::new(v);
              Some(std::ptr::read(&*v as *const $inner<u8> as *const $inner<L>))
            }
            Self::U16(v) if tid == std::any::TypeId::of::<u16>() => {
              let v = std::mem::ManuallyDrop::new(v);
              Some(std::ptr::read(&*v as *const $inner<u16> as *const $inner<L>))
            }
            Self::U32(v) if tid == std::any::TypeId::of::<u32>() => {
              let v = std::mem::ManuallyDrop::new(v);
              Some(std::ptr::read(&*v as *const $inner<u32> as *const $inner<L>))
            }
            Self::U64(v) if tid == std::any::TypeId::of::<u64>() => {
              let v = std::mem::ManuallyDrop::new(v);
              Some(std::ptr::read(&*v as *const $inner<u64> as *const $inner<L>))
            }
            _ => None,
          }
        }
      }

      #[allow(dead_code)]
      pub fn downcast_ref<L: Latent>(&self) -> Option<&$inner<L>> {
        let tid = std::any::TypeId::of::<L>();
        unsafe {
          match self {
            Self::U8(v) if tid == std::any::TypeId::of::<u8>() => {
              Some(&*(v as *const $inner<u8> as *const $inner<L>))
            }
            Self::U16(v) if tid == std::any::TypeId::of::<u16>() => {
              Some(&*(v as *const $inner<u16> as *const $inner<L>))
            }
            Self::U32(v) if tid == std::any::TypeId::of::<u32>() => {
              Some(&*(v as *const $inner<u32> as *const $inner<L>))
            }
            Self::U64(v) if tid == std::any::TypeId::of::<u64>() => {
              Some(&*(v as *const $inner<u64> as *const $inner<L>))
            }
            _ => None,
          }
        }
      }
    }
  };
}

macro_rules! match_latent_enum {
    (
    $val:expr,
    $enum_name:ident < $l:ident > ( $inner:pat ) => $body:expr $(,)?
  ) => {
        match $val {
            $enum_name::U8($inner) => {
                type $l = u8;
                $body
            }
            $enum_name::U16($inner) => {
                type $l = u16;
                $body
            }
            $enum_name::U32($inner) => {
                type $l = u32;
                $body
            }
            $enum_name::U64($inner) => {
                type $l = u64;
                $body
            }
        }
    };
    (
    $val:expr,
    $enum_name:ident < $l:ident > => $body:expr $(,)?
  ) => {
        match $val {
            $enum_name::U8 => {
                type $l = u8;
                $body
            }
            $enum_name::U16 => {
                type $l = u16;
                $body
            }
            $enum_name::U32 => {
                type $l = u32;
                $body
            }
            $enum_name::U64 => {
                type $l = u64;
                $body
            }
        }
    };
}

pub(crate) use {define_latent_enum, define_number_enum, match_latent_enum, match_number_enum};
