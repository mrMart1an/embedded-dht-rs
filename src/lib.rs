#![doc = include_str!("../README.md")]
#![no_std]

#[cfg(feature = "fixed")]
use fixed::types::I16F16;
#[cfg(feature = "ufmt")]
use ufmt::derive::uDebug;

mod dht;

#[cfg(feature = "dht11")]
pub mod dht11;

#[cfg(feature = "dht20")]
pub mod dht20;

#[cfg(feature = "dht22")]
pub mod dht22;

#[cfg(not(feature = "fixed"))]
pub(crate) type Float = f32;
#[cfg(feature = "fixed")]
pub(crate) type Float = I16F16;

/// Represents a reading from the sensor.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "ufmt", derive(uDebug))]
pub struct SensorReading<T> {
    pub humidity: T,
    pub temperature: T,
}

/// Possible errors when interacting with the sensor.
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "ufmt", derive(uDebug))]
pub enum SensorError {
    ChecksumMismatch,
    Timeout,
    PinError,
}
