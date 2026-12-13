//! Microsoft OAuth 2.0 device-code authentication, Xbox Live, XSTS, Minecraft Services
//! login, game ownership verification (`entitlements/mcstore`), and token renewal.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Required OAuth scopes for Minecraft Java personal accounts.
pub const OAUTH_SCOPE: &str = "XboxLive.signin offline_access";
/// Renew Minecraft token when less than 1 hour remains before expiry.
pub const RENEW_BEFORE_SECS: u64 = 3600;

/// Service URLs used for Microsoft & Minecraft authentication (overrideable in tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthEndpoints {
    pub microsoft_oauth_base: String,
    pub xbox_user_auth: String,
    pub xsts_authorize: String,
    pub minecraft_services_base: String,
}

impl Default for AuthEndpoints {
    fn default() -> Self {
        Self::live()
    }
}

impl AuthEndpoints {
    /// Production Microsoft/Xbox/Minecraft authentication endpoints.
    pub fn live() -> Self {
        Self {
            microsoft_oauth_base: "https://login.microsoftonline.com/consumers/oauth2/v2.0"
                .to_owned(),
            xbox_user_auth: "https://user.auth.xboxlive.com/user/authenticate".to_owned(),
            xsts_authorize: "https://xsts.auth.xboxlive.com/xsts/authorize".to_owned(),
            minecraft_services_base: "https://api.minecraftservices.com".to_owned(),
        }
    }
}

/// Device-code prompt returned by Microsoft OAuth 2.0 `/devicecode`.
#[derive(Clone, PartialEq, Eq)]
pub struct DeviceCodePrompt {
    pub user_code: String,
    pub verification_uri: String,
    pub interval_secs: u64,
    pub expires_at_unix: u64,
    device_code: String,
}

impl std::fmt::Debug for DeviceCodePrompt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceCodePrompt")
            .field("user_code", &self.user_code)
            .field("verification_uri", &self.verification_uri)
            .finish_non_exhaustive()
    }
}

/// OAuth token pair returned from Microsoft token endpoint.
#[derive(Clone)]
pub struct MicrosoftTokens {
    pub access_token: String,
    pub refresh_token: String,
}

impl std::fmt::Debug for MicrosoftTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MicrosoftTokens(<redacted>)")
    }
}

/// Result of polling the Microsoft device-code `/token` endpoint.
#[derive(Debug)]
pub enum DevicePollResult {
    Pending,
    SlowDown,
    Authorized(MicrosoftTokens),
}

/// Authenticated Minecraft profile details returned by `minecraftservices.com/minecraft/profile`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticatedMinecraftProfile {
    pub uuid: String,
    pub name: String,
    pub skin_url: Option<String>,
    pub cape_url: Option<String>,
    pub xuid: Option<String>,
}

/// Secrets persisted securely in Windows Credential Manager or encrypted file store.
#[derive(Clone, Serialize, Deserialize)]
pub struct AccountSecrets {
    pub refresh_token: String,
    pub minecraft_token: String,
    pub expires_at_unix: u64,
    pub owns_minecraft: bool,
    pub xuid: Option<String>,
}

impl std::fmt::Debug for AccountSecrets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccountSecrets")
            .field("expires_at_unix", &self.expires_at_unix)
            .field("owns_minecraft", &self.owns_minecraft)
            .finish_non_exhaustive()
    }
}

impl AccountSecrets {
    /// Returns true if the Minecraft access token needs refresh.
    pub fn needs_renewal(&self) -> bool {
        now_unix().saturating_add(RENEW_BEFORE_SECS) >= self.expires_at_unix
    }
}

/// Reads the configured Azure Application (client) ID from `RUSTXCRAFT_MSA_CLIENT_ID`
/// (falling back to `KURIZON_MSA_CLIENT_ID` if set).
pub fn configured_client_id() -> Option<String> {
    for var in ["RUSTXCRAFT_MSA_CLIENT_ID", "KURIZON_MSA_CLIENT_ID"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .user_agent(&format!("RustxCraft/{}", env!("CARGO_PKG_VERSION")))
        .build()
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn send_form(url: &str, form: &[(&str, &str)], service: &str) -> Result<(u16, Value), String> {
    let resp = match http_agent().post(url).send_form(form) {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(t)) => {
            return Err(format!("Could not reach {service}: {t}"));
        }
    };
    let status = resp.status();
    let body = resp.into_string().unwrap_or_default();
    Ok((status, serde_json::from_str(&body).unwrap_or(Value::Null)))
}

fn send_json(
    url: &str,
    payload: Value,
    bearer: Option<&str>,
    service: &str,
) -> Result<(u16, Value), String> {
    let mut req = http_agent().post(url).set("Accept", "application/json");
    if let Some(token) = bearer {
        req = req.set("Authorization", &format!("Bearer {token}"));
    }
    let resp = match req.send_json(payload) {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(t)) => {
            return Err(format!("Could not reach {service}: {t}"));
        }
    };
    let status = resp.status();
    let body = resp.into_string().unwrap_or_default();
    Ok((status, serde_json::from_str(&body).unwrap_or(Value::Null)))
}

fn get_json(url: &str, bearer: &str, service: &str) -> Result<(u16, Value), String> {
    let resp = match http_agent()
        .get(url)
        .set("Accept", "application/json")
        .set("Authorization", &format!("Bearer {bearer}"))
        .call()
    {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(t)) => {
            return Err(format!("Could not reach {service}: {t}"));
        }
    };
    let status = resp.status();
    let body = resp.into_string().unwrap_or_default();
    Ok((status, serde_json::from_str(&body).unwrap_or(Value::Null)))
}

/// Step 1: Requests a Microsoft OAuth 2.0 device code for the `consumers` tenant.
pub fn request_device_code(
    ep: &AuthEndpoints,
    client_id: &str,
) -> Result<DeviceCodePrompt, String> {
    let url = format!(
        "{}/devicecode",
        ep.microsoft_oauth_base.trim_end_matches('/')
    );
    let (status, json) = send_form(
        &url,
        &[("client_id", client_id), ("scope", OAUTH_SCOPE)],
        "Microsoft OAuth",
    )?;
    if status != 200 {
        return Err(format_oauth_error(&json));
    }
    let user_code = json["user_code"]
        .as_str()
        .ok_or("Microsoft response missing user_code")?
        .to_owned();
    let device_code = json["device_code"]
        .as_str()
        .ok_or("Microsoft response missing device_code")?
        .to_owned();
    let verification_uri = json["verification_uri"]
        .as_str()
        .unwrap_or("https://www.microsoft.com/link")
        .to_owned();
    let interval_secs = json["interval"].as_u64().unwrap_or(5).max(1);
    let expires_in = json["expires_in"].as_u64().unwrap_or(900);
    Ok(DeviceCodePrompt {
        user_code,
        verification_uri,
        interval_secs,
        expires_at_unix: now_unix().saturating_add(expires_in),
        device_code,
    })
}

/// Step 2: Polls the Microsoft `/token` endpoint once for device-code completion.
pub fn poll_device_code(
    ep: &AuthEndpoints,
    client_id: &str,
    prompt: &DeviceCodePrompt,
) -> Result<DevicePollResult, String> {
    let url = format!("{}/token", ep.microsoft_oauth_base.trim_end_matches('/'));
    let (status, json) = send_form(
        &url,
        &[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id),
            ("device_code", &prompt.device_code),
        ],
        "Microsoft OAuth",
    )?;
    if status == 200 {
        return Ok(DevicePollResult::Authorized(parse_ms_tokens(&json)?));
    }
    match json["error"].as_str() {
        Some("authorization_pending") => Ok(DevicePollResult::Pending),
        Some("slow_down") => Ok(DevicePollResult::SlowDown),
        _ => Err(format_oauth_error(&json)),
    }
}

/// Renews Microsoft tokens via an existing `refresh_token`.
pub fn refresh_microsoft_token(
    ep: &AuthEndpoints,
    client_id: &str,
    refresh_token: &str,
) -> Result<MicrosoftTokens, String> {
    let url = format!("{}/token", ep.microsoft_oauth_base.trim_end_matches('/'));
    let (status, json) = send_form(
        &url,
        &[
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh_token),
            ("scope", OAUTH_SCOPE),
        ],
        "Microsoft OAuth",
    )?;
    if status != 200 {
        return Err(format_oauth_error(&json));
    }
    parse_ms_tokens(&json)
}

/// Steps 3–7: Exchanges Microsoft access token -> XBL -> XSTS -> Minecraft token ->
/// verifies Minecraft Java Edition ownership -> loads Minecraft profile.
pub fn complete_minecraft_login(
    ep: &AuthEndpoints,
    ms_tokens: &MicrosoftTokens,
) -> Result<(AuthenticatedMinecraftProfile, AccountSecrets), String> {
    // Step 3: Xbox Live User Authenticate
    let (xbl_status, xbl) = send_json(
        &ep.xbox_user_auth,
        json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={}", ms_tokens.access_token),
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT",
        }),
        None,
        "Xbox Live",
    )?;
    if xbl_status != 200 {
        return Err(format!(
            "Xbox Live authentication failed (HTTP {xbl_status})"
        ));
    }
    let xbl_token = xbl["Token"]
        .as_str()
        .ok_or("Xbox Live response missing Token")?;
    let user_hash = xbl["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .ok_or("Xbox Live response missing user hash")?;

    // Step 4: XSTS Authorize
    let (xsts_status, xsts) = send_json(
        &ep.xsts_authorize,
        json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [xbl_token],
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT",
        }),
        None,
        "Xbox XSTS",
    )?;
    if xsts_status != 200 {
        return Err(format_xsts_error(&xsts, xsts_status));
    }
    let xsts_token = xsts["Token"]
        .as_str()
        .ok_or("XSTS response missing Token")?;
    let xuid = xsts["DisplayClaims"]["xui"][0]["xid"]
        .as_str()
        .map(str::to_owned);

    // Step 5: Minecraft Services Login with Xbox (`launcher/login` primary, `login_with_xbox` fallback)
    let mc_base = ep.minecraft_services_base.trim_end_matches('/');
    let xtoken = format!("XBL3.0 x={user_hash};{xsts_token}");
    let primary = send_json(
        &format!("{mc_base}/launcher/login"),
        json!({ "xtoken": xtoken, "platform": "PC_LAUNCHER" }),
        None,
        "Minecraft Services",
    );
    let (mc_access_token, expires_in) = match primary {
        Ok((200, ref body)) if body["access_token"].as_str().is_some() => (
            body["access_token"].as_str().unwrap().to_owned(),
            body["expires_in"].as_u64().unwrap_or(86_400),
        ),
        _ => {
            let (mc_status, mc_auth) = send_json(
                &format!("{mc_base}/authentication/login_with_xbox"),
                json!({ "identityToken": xtoken }),
                None,
                "Minecraft Services",
            )?;
            if mc_status != 200 {
                return Err(format!(
                    "Minecraft authentication failed (HTTP {mc_status}): {}",
                    mc_auth["errorMessage"].as_str().unwrap_or("unknown error")
                ));
            }
            (
                mc_auth["access_token"]
                    .as_str()
                    .ok_or("Minecraft auth missing access_token")?
                    .to_owned(),
                mc_auth["expires_in"].as_u64().unwrap_or(86_400),
            )
        }
    };

    // Step 6: Entitlements check (never bypassed)
    let (ent_status, entitlements) = get_json(
        &format!("{mc_base}/entitlements/mcstore"),
        &mc_access_token,
        "Minecraft Entitlements",
    )?;
    if ent_status != 200 {
        return Err(format!(
            "Failed checking Minecraft game ownership (HTTP {ent_status})"
        ));
    }
    let owns_minecraft = entitlements["items"].as_array().is_some_and(|items| {
        items.iter().any(|item| {
            matches!(
                item["name"].as_str(),
                Some("product_minecraft" | "game_minecraft")
            )
        })
    });
    if !owns_minecraft {
        return Err(
            "This Microsoft account does not own Minecraft: Java Edition. Sign in with an account that owns the game for online-mode play, or use an Offline Profile for offline-mode/LAN servers."
                .to_owned(),
        );
    }

    // Step 7: Minecraft Profile
    let (prof_status, profile_json) = get_json(
        &format!("{mc_base}/minecraft/profile"),
        &mc_access_token,
        "Minecraft Profile",
    )?;
    if prof_status == 404 {
        return Err(
            "This Microsoft account owns Minecraft but has no profile yet. Create a profile at minecraft.net first."
                .to_owned(),
        );
    }
    if prof_status != 200 {
        return Err(format!(
            "Failed loading Minecraft profile (HTTP {prof_status})"
        ));
    }

    let uuid = profile_json["id"]
        .as_str()
        .ok_or("Minecraft profile missing id")?
        .to_owned();
    let name = profile_json["name"]
        .as_str()
        .ok_or("Minecraft profile missing name")?
        .to_owned();
    let skin_url = profile_json["skins"]
        .as_array()
        .and_then(|s| {
            s.iter()
                .find(|entry| entry["state"].as_str() == Some("ACTIVE"))
        })
        .and_then(|s| s["url"].as_str())
        .map(str::to_owned);
    let cape_url = profile_json["capes"]
        .as_array()
        .and_then(|c| {
            c.iter()
                .find(|entry| entry["state"].as_str() == Some("ACTIVE"))
        })
        .and_then(|c| c["url"].as_str())
        .map(str::to_owned);

    let profile = AuthenticatedMinecraftProfile {
        uuid,
        name,
        skin_url,
        cape_url,
        xuid: xuid.clone(),
    };
    let secrets = AccountSecrets {
        refresh_token: ms_tokens.refresh_token.clone(),
        minecraft_token: mc_access_token,
        expires_at_unix: now_unix().saturating_add(expires_in),
        owns_minecraft,
        xuid,
    };
    Ok((profile, secrets))
}

fn parse_ms_tokens(json: &Value) -> Result<MicrosoftTokens, String> {
    let access_token = json["access_token"]
        .as_str()
        .ok_or("Microsoft token response missing access_token")?
        .to_owned();
    let refresh_token = json["refresh_token"]
        .as_str()
        .ok_or("Microsoft token response missing refresh_token")?
        .to_owned();
    Ok(MicrosoftTokens {
        access_token,
        refresh_token,
    })
}

fn format_oauth_error(json: &Value) -> String {
    match json["error"].as_str() {
        Some("authorization_declined") => "Microsoft sign-in was declined.".to_owned(),
        Some("expired_token") => "The device code expired. Start sign-in again.".to_owned(),
        Some("invalid_grant") => "Your Microsoft sign-in expired. Sign in again.".to_owned(),
        Some(code) => format!(
            "Microsoft sign-in failed ({code}): {}",
            json["error_description"]
                .as_str()
                .unwrap_or("unknown error")
        ),
        None => "Microsoft sign-in failed.".to_owned(),
    }
}

fn format_xsts_error(json: &Value, status: u16) -> String {
    match json["XErr"].as_u64() {
        Some(2148916233) => "This Microsoft account has no Xbox profile yet.".to_owned(),
        Some(2148916235) => "Xbox Live is not available in your country/region.".to_owned(),
        Some(2148916236 | 2148916237) => {
            "This account requires adult age verification on xbox.com.".to_owned()
        }
        Some(2148916238) => {
            "Child Xbox accounts must be added to a Microsoft Family group.".to_owned()
        }
        Some(code) => format!("Xbox XSTS rejected authentication (XErr {code}, HTTP {status})."),
        None => format!("Xbox XSTS rejected authentication (HTTP {status})."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn mock_auth_server(owns: bool) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming().take(5) {
                let mut stream = stream.unwrap();
                let mut raw = Vec::new();
                let mut chunk = [0u8; 1024];
                let header_end = loop {
                    let n = stream.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break raw.len();
                    }
                    raw.extend_from_slice(&chunk[..n]);
                    if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                };
                let headers = String::from_utf8_lossy(&raw[..header_end]).into_owned();
                let content_len = headers
                    .lines()
                    .find_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                while raw.len() < header_end + content_len {
                    let n = stream.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    raw.extend_from_slice(&chunk[..n]);
                }
                let first_line = headers.lines().next().unwrap_or("");
                let body = if first_line.contains("/xbl") {
                    r#"{"Token":"xbl-tok","DisplayClaims":{"xui":[{"uhs":"uhs123"}]}}"#
                } else if first_line.contains("/xsts") {
                    r#"{"Token":"xsts-tok","DisplayClaims":{"xui":[{"xid":"xuid999"}]}}"#
                } else if first_line.contains("/launcher/login")
                    || first_line.contains("/authentication/login_with_xbox")
                {
                    r#"{"access_token":"mc-jwt-tok","expires_in":86400}"#
                } else if first_line.contains("/entitlements/mcstore") {
                    if owns {
                        r#"{"items":[{"name":"product_minecraft"},{"name":"game_minecraft"}]}"#
                    } else {
                        r#"{"items":[]}"#
                    }
                } else if first_line.contains("/minecraft/profile") {
                    r#"{"id":"0123456789abcdef0123456789abcdef","name":"Chrolo","skins":[{"state":"ACTIVE","url":"https://textures.minecraft.net/skin"}],"capes":[]}"#
                } else {
                    "{}"
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
                let _ = stream.shutdown(std::net::Shutdown::Write);
            }
        });
        (base, handle)
    }

    #[test]
    fn verifies_minecraft_ownership_and_rejects_non_owners() {
        let (base, h1) = mock_auth_server(true);
        let ep = AuthEndpoints {
            microsoft_oauth_base: base.clone(),
            xbox_user_auth: format!("{base}/xbl"),
            xsts_authorize: format!("{base}/xsts"),
            minecraft_services_base: base.clone(),
        };
        let tokens = MicrosoftTokens {
            access_token: "ms-acc".into(),
            refresh_token: "ms-ref".into(),
        };
        let (profile, secrets) = complete_minecraft_login(&ep, &tokens).unwrap();
        assert_eq!(profile.name, "Chrolo");
        assert!(secrets.owns_minecraft);
        assert_eq!(secrets.minecraft_token, "mc-jwt-tok");
        let _ = h1.join();

        let (base2, h2) = mock_auth_server(false);
        let ep2 = AuthEndpoints {
            microsoft_oauth_base: base2.clone(),
            xbox_user_auth: format!("{base2}/xbl"),
            xsts_authorize: format!("{base2}/xsts"),
            minecraft_services_base: base2.clone(),
        };
        let err = complete_minecraft_login(&ep2, &tokens).unwrap_err();
        assert!(err.contains("does not own Minecraft"));
        // Unblock the 5th accept in non-owner run since profile endpoint wasn't called.
        let _ = std::net::TcpStream::connect(base2.trim_start_matches("http://"));
        let _ = h2.join();
    }
}
