//! HTTP aus einem Modul (ABI 4). Das Modul nennt URL, Methode, Kopfzeilen und
//! Koerper; der Browser fuehrt die Anfrage aus, ueber den Netzweg des Profils
//! (Proxy/VPN), und nur zu Origins, die ein Mensch im Freigabe-Eintrag des
//! Moduls eingetragen hat. Jede andere Origin wird mit einem Code abgewiesen
//! ([`Fehler::Abgewiesen`]); ohne eingetragene Origins gibt es kein Netz.
//!
//! Schluessel (Tokens, API-Schluessel) kennt das Modul nie als Wert: es nennt
//! nur ein Handle ([`Anfrage::schluessel`]), der Browser setzt den Wert ein.
//!
//! ```
//! use jhmod_modul::http::Anfrage;
//!
//! let a = Anfrage::get("https://api.beispiel.de/v1/stand").kopfzeile("Accept", "application/json");
//! assert_eq!(a.als_json()["methode"], "GET");
//! ```
//!
//! Grenzen (im Vertrag): `httpJeEreignis` Anfragen je Ereignis (sie zaehlen auch
//! zu `rufeJeEreignis`), `httpAntwortMaxBytes` Laenge der ganzen Antwort,
//! `httpZeitSekunden` Zeitgrenze je Anfrage. Antworten sind Text (UTF-8).

use serde_json::{json, Map, Value};

use crate::Antwort;

/// Werkzeugname, unter dem der Host die Anfrage kennt (nur ueber `jhmod.http`).
pub const NAME: &str = "jhmod.http";

/// Eine Anfrage. Schluessel nur als Handle.
#[derive(Debug, Clone, PartialEq)]
pub struct Anfrage {
    url: String,
    methode: &'static str,
    kopfzeilen: Vec<(String, String)>,
    koerper: Option<String>,
    schluessel: Vec<(String, String)>,
}

impl Anfrage {
    fn neu(methode: &'static str, url: &str, koerper: Option<&str>) -> Anfrage {
        Anfrage {
            url: url.to_string(),
            methode,
            kopfzeilen: Vec::new(),
            koerper: koerper.map(str::to_string),
            schluessel: Vec::new(),
        }
    }

    /// GET.
    pub fn get(url: &str) -> Anfrage {
        Anfrage::neu("GET", url, None)
    }
    /// POST mit Koerper.
    pub fn post(url: &str, koerper: &str) -> Anfrage {
        Anfrage::neu("POST", url, Some(koerper))
    }
    /// PUT mit Koerper.
    pub fn put(url: &str, koerper: &str) -> Anfrage {
        Anfrage::neu("PUT", url, Some(koerper))
    }
    /// DELETE.
    pub fn loeschen(url: &str) -> Anfrage {
        Anfrage::neu("DELETE", url, None)
    }

    /// Setzt eine Kopfzeile (Cookie, Host und Proxy-Kopfzeilen weist der Host ab).
    pub fn kopfzeile(mut self, name: &str, wert: &str) -> Anfrage {
        self.kopfzeilen.push((name.to_string(), wert.to_string()));
        self
    }

    /// Setzt die Kopfzeile `name` aus dem Schluessel mit dem Handle `handle`.
    /// Der Wert bleibt beim Browser; das Modul sieht ihn nie.
    pub fn schluessel(mut self, name: &str, handle: &str) -> Anfrage {
        self.schluessel.push((name.to_string(), handle.to_string()));
        self
    }

    /// Die Anfrage so, wie sie an den Host geht.
    pub fn als_json(&self) -> Value {
        let paare = |p: &[(String, String)]| -> Value {
            Value::Object(p.iter().map(|(k, v)| (k.clone(), Value::String(v.clone()))).collect::<Map<_, _>>())
        };
        let mut v = json!({ "url": self.url, "methode": self.methode, "kopfzeilen": paare(&self.kopfzeilen) });
        if let Some(k) = &self.koerper {
            v["koerper"] = Value::String(k.clone());
        }
        if !self.schluessel.is_empty() {
            v["schluessel"] = paare(&self.schluessel);
        }
        v
    }
}

/// Antwort des Servers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpAntwort {
    /// HTTP-Status (auch 4xx und 5xx sind Antworten, kein Fehler).
    pub status: u16,
    /// Koerper als Text.
    pub koerper: String,
}

/// Warum keine Antwort kam.
#[derive(Debug, Clone, PartialEq)]
pub enum Fehler {
    /// Der Host hat abgewiesen, etwa `jhmod.http_origin_nicht_freigegeben`.
    Abgewiesen {
        /// Maschinenlesbarer Grund.
        code: String,
        /// Satz fuer Menschen.
        message: String,
        /// Was stattdessen zu tun ist, falls bekannt.
        next: Option<String>,
    },
    /// Kein Ergebnis: Grenze (zu viele Anfragen, zu grosse Antwort), Abbruch oder Host-Fehler.
    Host(String),
}

impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fehler::Abgewiesen { code, message, .. } => write!(f, "{code}: {message}"),
            Fehler::Host(t) => f.write_str(t),
        }
    }
}

impl std::error::Error for Fehler {}

/// Liest die Antwort des Hosts auf `jhmod.http`.
pub fn auswerten(antwort: Antwort) -> Result<HttpAntwort, Fehler> {
    match antwort {
        Antwort::Ok(v) => {
            let status = v.get("status").and_then(Value::as_u64).and_then(|s| u16::try_from(s).ok());
            let koerper = v.get("koerper").and_then(Value::as_str);
            match (status, koerper) {
                (Some(status), Some(k)) => Ok(HttpAntwort { status, koerper: k.to_string() }),
                _ => Err(Fehler::Host("Antwort ohne status oder koerper".into())),
            }
        }
        Antwort::Abgewiesen { code, message, next } => Err(Fehler::Abgewiesen { code, message, next }),
        Antwort::Fehler(t) => Err(Fehler::Host(t)),
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "jhmod")]
extern "C" {
    #[link_name = "http"]
    fn host_http(a_ptr: *const u8, a_len: i32) -> i32;
    #[link_name = "antwort"]
    fn host_antwort(ptr: *mut u8, cap: i32) -> i32;
}

/// Schickt die Anfrage und wartet auf die Antwort.
pub fn senden(anfrage: &Anfrage) -> Result<HttpAntwort, Fehler> {
    let args = anfrage.als_json();
    #[cfg(target_arch = "wasm32")]
    {
        let text = args.to_string();
        // SAFETY: Zeiger und Laenge gehoeren zum lokalen String.
        let n = unsafe { host_http(text.as_ptr(), text.len() as i32) };
        if n < 0 {
            return auswerten(Antwort::aus_rufcode(n));
        }
        let mut puffer = vec![0u8; n as usize];
        // SAFETY: puffer hat n beschreibbare Bytes.
        let k = unsafe { host_antwort(puffer.as_mut_ptr(), n) };
        if k < 0 {
            return Err(Fehler::Host("Antwort nicht lesbar".into()));
        }
        puffer.truncate(k as usize);
        auswerten(match serde_json::from_slice::<Value>(&puffer) {
            Ok(v) => Antwort::aus_json(v),
            Err(_) => Antwort::Fehler("Antwort ist kein JSON".into()),
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // In Tests antwortet der Ersatz (crate::ersatz) unter dem Namen NAME.
        auswerten(crate::werkzeug_ersatz(NAME, &args))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anfrage_traegt_schluessel_nur_als_handle() {
        let v = Anfrage::post("https://a.de/x", "{}")
            .kopfzeile("Accept", "x")
            .schluessel("Authorization", "mein-handle")
            .als_json();
        assert_eq!(v["methode"], "POST");
        assert_eq!(v["koerper"], "{}");
        assert_eq!(v["schluessel"]["Authorization"], "mein-handle");
        assert!(v["kopfzeilen"].get("Authorization").is_none());
    }

    #[test]
    fn ersatz_antwortet_und_weist_ab() {
        crate::ersatz::setzen(|name, args| {
            assert_eq!(name, NAME);
            if args["url"] == "https://frei.de/" {
                json!({"ok": true, "ergebnis": {"status": 200, "koerper": "hallo"}})
            } else {
                json!({"ok": false, "code": "jhmod.http_origin_nicht_freigegeben", "message": "nein", "next": "Ein Mensch traegt sie ein."})
            }
        });
        assert_eq!(
            senden(&Anfrage::get("https://frei.de/")).unwrap(),
            HttpAntwort { status: 200, koerper: "hallo".into() }
        );
        match senden(&Anfrage::get("https://fremd.de/")) {
            Err(Fehler::Abgewiesen { code, next, .. }) => {
                assert_eq!(code, "jhmod.http_origin_nicht_freigegeben");
                assert!(next.is_some());
            }
            e => panic!("{e:?}"),
        }
        crate::ersatz::entfernen();
        assert!(matches!(senden(&Anfrage::get("https://frei.de/")), Err(Fehler::Host(_))));
    }

    #[test]
    fn werkzeugname_wie_im_vertrag() {
        let v: Value = serde_json::from_str(crate::VERTRAG).unwrap();
        assert_eq!(v["http"]["werkzeugName"], NAME);
    }
}
