use core::num::TryFromIntError;

use crate::consts::ModbusErrorCode;

#[allow(clippy::module_name_repetitions)]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ErrorKind {
    OOB,
    OOBContext,
    FrameBroken,
    FrameCRCError,
    IllegalFunction,
    IllegalDataAddress,
    IllegalDataValue,
    SlaveDeviceFailure,
    Acknowledge,
    SlaveDeviceBusy,
    NegativeAcknowledge,
    MemoryParityError,
    GatewayPathUnavailable,
    GatewayTargetFailed,
    CommunicationError,
    UnknownError,
    Utf8Error,
    ReadCallOnWriteFrame,
    WriteCallOnReadFrame,
}

impl ErrorKind {
    pub fn from_modbus_error(code: u8) -> Self {
        match code {
            0x01 => ErrorKind::IllegalFunction,
            0x02 => ErrorKind::IllegalDataAddress,
            0x03 => ErrorKind::IllegalDataValue,
            0x04 => ErrorKind::SlaveDeviceFailure,
            0x05 => ErrorKind::Acknowledge,
            0x06 => ErrorKind::SlaveDeviceBusy,
            0x07 => ErrorKind::NegativeAcknowledge,
            0x08 => ErrorKind::MemoryParityError,
            0x0A => ErrorKind::GatewayPathUnavailable,
            0x0B => ErrorKind::GatewayTargetFailed,
            _ => ErrorKind::UnknownError,
        }
    }

    pub fn is_modbus_error(&self) -> bool {
        matches!(
            self,
            Self::IllegalFunction
                | Self::IllegalDataAddress
                | Self::IllegalDataValue
                | Self::SlaveDeviceFailure
                | Self::Acknowledge
                | Self::SlaveDeviceBusy
                | Self::NegativeAcknowledge
                | Self::MemoryParityError
                | Self::GatewayPathUnavailable
                | Self::GatewayTargetFailed
                | Self::CommunicationError
        )
    }

    pub fn to_modbus_error(&self) -> Result<ModbusErrorCode, ErrorKind> {
        match self {
            Self::IllegalFunction => Ok(ModbusErrorCode::IllegalFunction),
            Self::IllegalDataAddress => Ok(ModbusErrorCode::IllegalDataAddress),
            Self::IllegalDataValue => Ok(ModbusErrorCode::IllegalDataValue),
            Self::SlaveDeviceFailure => Ok(ModbusErrorCode::SlaveDeviceFailure),
            Self::Acknowledge => Ok(ModbusErrorCode::Acknowledge),
            Self::SlaveDeviceBusy => Ok(ModbusErrorCode::SlaveDeviceBusy),
            Self::NegativeAcknowledge => Ok(ModbusErrorCode::NegativeAcknowledge),
            Self::MemoryParityError => Ok(ModbusErrorCode::MemoryParityError),
            Self::GatewayPathUnavailable => Ok(ModbusErrorCode::GatewayPathUnavailable),
            Self::GatewayTargetFailed => Ok(ModbusErrorCode::GatewayTargetFailed),
            Self::CommunicationError => Ok(ModbusErrorCode::InvalidCrc),
            _ => Err(*self),
        }
    }
}

impl core::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let msg: &str = match self {
            ErrorKind::OOB => "OUT OF BUFFER",
            ErrorKind::OOBContext => "OUT OF BUFFER IN CONTEXT",
            ErrorKind::FrameBroken => "FRAME BROKEN",
            ErrorKind::FrameCRCError => "FRAME CRC ERROR",
            ErrorKind::IllegalFunction => "MODBUS ERROR CODE 01 - ILLEGAL FUNCTION",
            ErrorKind::IllegalDataAddress => "MODBUS ERROR CODE 02 - ILLEGAL DATA ADDRESS",
            ErrorKind::IllegalDataValue => "MODBUS ERROR CODE 03 - ILLEGAL DATA VALUE",
            ErrorKind::SlaveDeviceFailure => "MODBUS ERROR CODE 04 - SLAVE DEVICE FAILURE",
            ErrorKind::Acknowledge => "MODBUS ERROR CODE 05 - ACKNOWLEDGE",
            ErrorKind::SlaveDeviceBusy => "MODBUS ERROR CODE 06 - SLAVE DEVICE BUSY",
            ErrorKind::NegativeAcknowledge => "MODBUS ERROR CODE 07 - NEGATIVE ACKNOWLEDGE",
            ErrorKind::MemoryParityError => "MODBUS ERROR CODE 08 - MEMORY PARITY ERROR",
            ErrorKind::GatewayPathUnavailable => "MODBUS ERROR CODE 10 - GATEWAY PATH UNAVAILABLE",
            ErrorKind::GatewayTargetFailed => {
                "MODBUS ERROR CODE 11 - GATEWAY TARGET DEVICE FAILED TO RESPOND"
            }
            ErrorKind::CommunicationError => {
                "MODBUS ERROR CODE 21 - Response CRC did not match calculated CRC"
            }
            ErrorKind::UnknownError => "UNKNOWN MODBUS ERROR",
            ErrorKind::Utf8Error => "UTF8 CONVERTION ERROR",
            ErrorKind::ReadCallOnWriteFrame => {
                "FRAME DESCRIBING WRITE HAD FUNCTION CALLED FOR FRAMES DESCRIBING READ"
            }
            ErrorKind::WriteCallOnReadFrame => {
                "FRAME DESCRIBING READ HAD FUNCTION CALLED FOR FRAMES DESCRIBING WRITE"
            }
        };
        write!(f, "{}", msg)
    }
}

impl From<TryFromIntError> for ErrorKind {
    fn from(_: TryFromIntError) -> Self {
        ErrorKind::OOB
    }
}

impl core::error::Error for ErrorKind {}

#[cfg(test)]
mod tests {
    use super::ErrorKind;
    use crate::consts::ModbusErrorCode;

    #[test]
    fn test_modbus_error_codes() {
        for (code, kind, error_code) in [
            (
                0x01,
                ErrorKind::IllegalFunction,
                ModbusErrorCode::IllegalFunction,
            ),
            (
                0x02,
                ErrorKind::IllegalDataAddress,
                ModbusErrorCode::IllegalDataAddress,
            ),
            (
                0x03,
                ErrorKind::IllegalDataValue,
                ModbusErrorCode::IllegalDataValue,
            ),
            (
                0x04,
                ErrorKind::SlaveDeviceFailure,
                ModbusErrorCode::SlaveDeviceFailure,
            ),
            (0x05, ErrorKind::Acknowledge, ModbusErrorCode::Acknowledge),
            (
                0x06,
                ErrorKind::SlaveDeviceBusy,
                ModbusErrorCode::SlaveDeviceBusy,
            ),
            (
                0x07,
                ErrorKind::NegativeAcknowledge,
                ModbusErrorCode::NegativeAcknowledge,
            ),
            (
                0x08,
                ErrorKind::MemoryParityError,
                ModbusErrorCode::MemoryParityError,
            ),
            (
                0x0A,
                ErrorKind::GatewayPathUnavailable,
                ModbusErrorCode::GatewayPathUnavailable,
            ),
            (
                0x0B,
                ErrorKind::GatewayTargetFailed,
                ModbusErrorCode::GatewayTargetFailed,
            ),
        ] {
            assert_eq!(ErrorKind::from_modbus_error(code), kind);
            assert_eq!(kind.to_modbus_error(), Ok(error_code));
            assert_eq!(ModbusErrorCode::try_from(code), Ok(error_code));
            assert_eq!(error_code.byte(), code);
        }
        // not defined by the Modbus specification
        for code in [0x09, 0x10] {
            assert_eq!(ErrorKind::from_modbus_error(code), ErrorKind::UnknownError);
            assert_eq!(
                ModbusErrorCode::try_from(code),
                Err(ErrorKind::UnknownError)
            );
        }
    }
}
