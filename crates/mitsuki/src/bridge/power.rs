use cxx_qt_lib::QString;

use crate::dbus::login1;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type PowerBridge = super::PowerRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_name = "canReboot"]
        fn can_reboot(self: &PowerBridge) -> bool;

        #[qinvokable]
        #[cxx_name = "canPowerOff"]
        fn can_power_off(self: &PowerBridge) -> bool;

        #[qinvokable]
        fn reboot(self: &PowerBridge) -> QString;

        #[qinvokable]
        #[cxx_name = "powerOff"]
        fn power_off(self: &PowerBridge) -> QString;
    }
}

#[derive(Default)]
pub struct PowerRust;

fn error_text(result: Result<(), String>) -> QString {
    QString::from(&result.err().unwrap_or_default())
}

impl qobject::PowerBridge {
    fn can_reboot(&self) -> bool {
        login1::can_reboot()
    }

    fn can_power_off(&self) -> bool {
        login1::can_power_off()
    }

    fn reboot(&self) -> QString {
        error_text(login1::reboot())
    }

    fn power_off(&self) -> QString {
        error_text(login1::power_off())
    }
}
