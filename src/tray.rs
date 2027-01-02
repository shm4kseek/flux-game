use crate::{config::*, i18n::t};
use serde_json::Value as V;
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};

#[derive(PartialEq, Eq, Default)]
pub struct Actions {
    pub vpn: &'static str,
    pub zap: &'static str,
    language: &'static str,
}
impl Actions {
    pub fn from_status(c: &V, status: &V, pending: &str) -> Self {
        let live = status[if flag(c, "UseHttp") { "http" } else { "socks" }].as_bool();
        let vpn = if matches!(pending, "connect" | "disconnect" | "open") {
            ""
        } else if text(c, "Happ").is_empty() {
            "vpnSettings"
        } else if num(c, "Kind") != 0 {
            "open"
        } else {
            match live {
                Some(true) => "disconnect",
                Some(false) => "connect",
                None => "",
            }
        };
        let zap = if matches!(pending, "zap" | "stopZap") {
            ""
        } else if text(c, "Profile").is_empty()
            || matches!(text(status, "zapInstall"), "broken" | "changed")
        {
            "zapSettings"
        } else {
            match status["zap"].as_bool() {
                Some(true) => "stopZap",
                Some(false) => "zap",
                None => "",
            }
        };
        Self {
            vpn,
            zap,
            language: crate::i18n::language(),
        }
    }
    pub fn accepts(&self, id: &str) -> bool {
        !id.is_empty() && (id == self.vpn || id == self.zap || matches!(id, "show" | "quit"))
    }
    pub fn menu(&self) -> tray_icon::menu::Result<Menu> {
        let client = match self.vpn {
            "connect" => t("tray.connect"),
            "disconnect" => t("tray.disconnect"),
            "open" => t("tray.openVpn"),
            "vpnSettings" => t("ui.connection_settings"),
            _ => t("tray.waitVpn"),
        };
        let zap = match self.zap {
            "zap" => t("tray.startZap"),
            "stopZap" => t("tray.stopZap"),
            "zapSettings" => t("ui.configure_zapret"),
            _ => t("tray.waitZap"),
        };
        Menu::with_items(&[
            &MenuItem::with_id("show", t("tray.show"), true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(self.vpn, client, !self.vpn.is_empty(), None),
            &MenuItem::with_id(self.zap, zap, !self.zap.is_empty(), None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id("quit", t("tray.quit"), true, None),
        ])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn tray_does_not_invert_delayed_click() {
        let c = json!({"Happ":"test.exe","Profile":"general.bat"});
        let on = json!({"socks":true,"zap":true});
        let off = json!({"socks":false,"zap":false});
        let a = Actions::from_status(&c, &on, "");
        assert!(a.accepts("disconnect") && a.accepts("stopZap"));
        assert!(!a.accepts("connect") && !a.accepts("zap"));
        let a = Actions::from_status(&c, &off, "");
        assert!(a.accepts("connect") && a.accepts("zap"));
        assert!(!a.accepts("disconnect") && !a.accepts("stopZap"));
        let a = Actions::from_status(&c, &on, "connect");
        assert!(!a.accepts("connect") && !a.accepts("disconnect"));
        assert!(a.accepts("quit") && a.accepts("show") && !a.accepts("foo"));
    }
    #[test]
    fn setup_and_other_clients() {
        let a = Actions::from_status(&json!({}), &V::Null, "");
        assert!(a.accepts("vpnSettings") && a.accepts("zapSettings"));
        let a = Actions::from_status(
            &json!({"Kind":1,"Happ":"other.exe","Profile":"bad.bat"}),
            &json!({"zapInstall":"broken"}),
            "",
        );
        assert!(a.accepts("open") && a.accepts("zapSettings"));
    }
    #[test]
    fn native_menu_builds() {
        let a = Actions::from_status(
            &json!({"Happ":"test.exe","Profile":"test.bat"}),
            &json!({"socks":false,"zap":true}),
            "",
        );
        let m = a.menu().unwrap();
        let items = m.items();
        assert_eq!(items.len(), 6);
        for (i, key) in [(0, "show"), (2, "connect"), (3, "stopZap"), (5, "quit")] {
            assert_eq!(items[i].id().0, key)
        }
    }
}
