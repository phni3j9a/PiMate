use super::*;
use settings::{line, section, setting_row};
use state::{Confirmation, MachineQuery, Maintenance};
#[derive(Default)]
pub(super) struct MachineData {
    loaded: bool,
    check: Value,
    devices: Value,
    github: Value,
    busy: bool,
    removing: bool,
    pending: Option<(Host, String, Decision)>,
}
enum Decision {
    Host(Box<Confirmation>),
    Remove(Option<Arc<Connection>>),
}
const LOCAL_WARNING: &str = "この端末からだけ接続情報と下書きを削除しますか？PC 側に登録が残る場合は、PC の Pi の /pimate devices で取り消してください。";
fn stale_machine_note(needs_pairing: bool, status: Option<&str>) -> &'static str {
    match status {
        Some("revoked") => "この端末の登録が取り消されました。登録し直してください。",
        Some("auth_failed") => {
            "登録した Host と接続先が一致しているか確認してください。認証できませんでした。"
        }
        Some("invalid_token") => "この端末の認証が無効です。登録し直してください。",
        _ if needs_pairing => "この端末の登録は無効です。登録し直してください。",
        _ => "接続先が変わりました。実行済みの操作は自動再送しません。",
    }
}
fn github_status(v: &Value) -> String {
    match (v["installed"].as_bool(), v["loggedIn"].as_bool()) {
        (Some(false), _) => "PC に GitHub CLI（gh）がありません".into(),
        (Some(true), Some(false)) => "PC で gh auth login を実行してください".into(),
        (Some(true), Some(true)) => {
            format!("{} でログイン中", v["login"].as_str().unwrap_or("GitHub"))
        }
        _ => "ログイン状態は未確認です".into(),
    }
}
fn provider_supported(caps: &Value) -> bool {
    caps["authSession"] == true && caps["providerAuth"] == true
}
impl Desktop {
    pub(super) fn machine_view(
        &mut self,
        n: &Navigation,
        p: &Colors,
        id: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(h) = self.hosts.iter().find(|h| h.id == id).cloned() else {
            return div().child("このマシンは登録されていません。");
        };
        let keep_removal = n.read(cx).machine.removing
            || matches!(
                n.read(cx).machine.pending,
                Some((_, _, Decision::Remove(_)))
            );
        if (!keep_removal && n.read(cx).page.as_ref().is_some_and(|p| !p.visible(self)))
            || n.read(cx)
                .machine
                .pending
                .as_ref()
                .is_some_and(|(shown, _, _)| shown != &h)
        {
            self.navigate(n, Route::Machine(id.into()), cx);
            n.update(cx, |s, _| {
                s.note = stale_machine_note(
                    h.needs_pairing,
                    self.machines
                        .get(id)
                        .and_then(|m| m.rows.get("host", "connection").as_str()),
                )
                .into();
            });
        }
        // Registration can appear before Desktop::attach supplies its connection.
        if n.read(cx).page.is_none()
            && let Ok(page) = self.open_machine(id)
        {
            n.update(cx, |s, _| s.page = Some(page));
        }
        let page = n.read(cx).page.clone().filter(|p| p.visible(self));
        if !self.dialog_focus.borrow().is_some()
            && let Some((fixed, warning, decision)) = n.update(cx, |s, _| s.machine.pending.take())
        {
            let nav = n.clone();
            let generation = nav.read(cx).generation.clone();
            let destructive = !matches!(&decision,Decision::Host(c) if !c.destructive());
            let label = match &decision {
                Decision::Host(c) => c.label(),
                Decision::Remove(_) => "マシンを削除",
            };
            self.confirm_action(
                label.into(),
                format!("{} · {}\n{warning}", fixed.name, fixed.address),
                (label, if destructive { "trash" } else { "refresh" }),
                w,
                cx,
                move |app, w, cx| {
                    if Arc::ptr_eq(&generation, &nav.read(cx).generation) {
                        app.confirm_machine(&nav, fixed, decision, w, cx)
                    }
                },
            );
        }
        let rows = self.machines.get(id).map(|m| &m.rows);
        let caps = rows.map(|r| r.get("host", "info")).unwrap_or(&Value::Null);
        let online =
            page.is_some() && rows.is_some_and(|r| r.get("host", "connection") == "connected");
        let supports = |name: &str| online && caps[name] == true;
        let dev = supports("pairedDevices");
        let gh = supports("githubStatus");
        let upd = supports("packageUpdate");
        if online && !n.read(cx).machine.loaded {
            n.update(cx, |s, _| {
                s.machine.loaded = true;
                s.machine.busy = true;
            });
            self.page_task(
                n,
                w,
                cx,
                async move |p| {
                    let mut results = [Value::Null, Value::Null, Value::Null];
                    let mut error = false;
                    for (i, (ok, q)) in [
                        (upd, MachineQuery::UpdateCheck),
                        (dev, MachineQuery::Devices),
                        (gh, MachineQuery::GithubStatus),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if ok {
                            match p.query(q).await {
                                Ok(v) => results[i] = v,
                                Err(_) => error = true,
                            }
                        }
                    }
                    (results, error)
                },
                |_, n, ([check, devices, github], error), _, cx| {
                    n.update(cx, |s, _| {
                        s.machine.busy = false;
                        s.machine.check = check;
                        s.machine.devices = devices["devices"].clone();
                        s.machine.github = github["status"].clone();
                        if error && s.note.is_empty() {
                            s.note = "PC の状態を一部確認できませんでした。".into();
                        }
                    });
                },
            );
        }
        let m = &n.read(cx).machine;
        let id = h.id.clone();
        let host_label = self.host_label(&h);
        let c = &m.check;
        let current = c["current"]
            .as_str()
            .or(caps["version"].as_str())
            .unwrap_or("");
        let latest = c["latest"].as_str().unwrap_or("");
        let cmp = settings::version_cmp(latest, current);
        let available = cmp == Some(std::cmp::Ordering::Greater);
        let mut update_status: String = if !online {
            "接続していません".into()
        } else if !upd {
            "この PC では更新を確認できません".into()
        } else if m.busy && c.is_null() {
            "確認中…".into()
        } else if available {
            format!("{latest} に更新できます")
        } else if cmp.is_some() {
            "最新です".into()
        } else {
            "最新版を確認できませんでした".into()
        };
        if online && available && c["canUpdate"] != true {
            update_status.push_str("。PC で更新してください。");
        }
        let conn = self.machines.get(&h.id).map(|m| m.conn.clone());
        let button = |label: &str, op: Option<Maintenance>, target: Option<String>| {
            let destructive = matches!(&op, None | Some(Maintenance::Revoke(_)));
            let label = label.to_string();
            let page = page.clone();
            let h = h.clone();
            let nav = n.clone();
            let id = SharedString::from(format!(
                "confirm-{label}-{}",
                target.as_deref().unwrap_or("")
            ));
            let conn = conn.clone();
            let handler = cx.listener(move |app, _, _: &mut Window, cx: &mut Context<Self>| {
                if !app.hosts.contains(&h) {
                    return;
                }
                let fixed = match &op {
                    None if dev => Ok((
                        "この端末から接続情報と下書きを削除し、PC 側の登録も取り消します。".into(),
                        Decision::Remove(conn.clone()),
                    )),
                    None => Ok((LOCAL_WARNING.into(), Decision::Remove(None))),
                    Some(a) => {
                        let Some(page) = &page else {
                            return;
                        };
                        let op = match a {
                            Maintenance::UpdateLatest => Maintenance::UpdateLatest,
                            Maintenance::Restart => Maintenance::Restart,
                            Maintenance::Revoke(i) => Maintenance::Revoke(i.clone()),
                        };
                        page.confirmation(op).map(|c| {
                            (
                                format!("{} {}", target.as_deref().unwrap_or(""), c.warning()),
                                Decision::Host(Box::new(c)),
                            )
                        })
                    }
                };
                nav.update(cx, |s, _| match fixed {
                    Ok((warning, decision)) => {
                        s.machine.pending = Some((h.clone(), warning, decision))
                    }
                    Err(_) => s.note = "対象が変わりました。マシンを開き直してください。".into(),
                });
                cx.notify();
            });
            Button::new(id)
                .small()
                .when(destructive, |b| b.danger())
                .label(label)
                .disabled(m.busy)
                .on_click(handler)
        };
        let version = setting_row(
            p,
            format!(
                "バージョン　{}",
                if current.is_empty() {
                    "未確認"
                } else {
                    current
                }
            ),
            update_status,
        )
        .when(upd && c["canUpdate"] == true && available, |row| {
            row.child(button(
                "更新…",
                Some(Maintenance::UpdateLatest),
                Some(format!("確認時の最新版は {latest} です。更新後に Host が再起動し、接続が一時切断されます。実行中の各 Pi は /reload または再起動まで旧版のままです。")),
            ))
        });
        let maint = section("PC の PiMate", p).child(
            p.group().child(version).child(p.separator()).child(
                setting_row(
                    p,
                    "Host",
                    if supports("hostRestart") {
                        "再起動中は接続がいったん切れます。"
                    } else {
                        "この接続からは再起動できません。"
                    },
                )
                .when(supports("hostRestart"), |row| {
                    row.child(button("再起動…", Some(Maintenance::Restart), None))
                }),
            ),
        );
        let mut devices = p.group();
        if let Some(list) = m.devices.as_array().filter(|_| online) {
            if list.is_empty() {
                devices = devices.child(p.caption("登録された端末はありません").p(px(14.)));
            }
            for (i, d) in list.iter().enumerate() {
                let name = d["name"].as_str().unwrap_or("端末");
                let sub = d["lastSeenAt"]
                    .as_i64()
                    .filter(|t| *t > 0)
                    .and_then(chrono::DateTime::from_timestamp_millis)
                    .map(|d| {
                        format!(
                            "最終接続 {}",
                            d.with_timezone(&chrono::Local).format("%Y/%m/%d")
                        )
                    })
                    .unwrap_or_else(|| "最終接続 未確認".into());
                let mut row = setting_row(p, name.to_owned(), sub);
                if d["current"] == true {
                    row = row.child(p.tag("この端末"));
                } else if let Some(id) = d["deviceId"].as_str().filter(|_| dev) {
                    row = row.child(button(
                        "取り消し…",
                        Some(Maintenance::Revoke(id.into())),
                        Some(format!("{name}（{id}）")),
                    ));
                }
                devices = devices.when(i > 0, |d| d.child(p.separator())).child(row);
            }
        } else {
            devices = devices.child(
                p.caption(if m.busy {
                    "確認中…"
                } else {
                    "端末一覧は未確認です"
                })
                .p(px(14.)),
            );
        }
        let summary = format!(
            "{}　{}",
            match caps["platform"].as_str() {
                Some("darwin") => "macOS",
                Some("linux") => "Linux",
                Some(v) => v,
                None => "OS 未確認",
            },
            rows.filter(|r| r.get("host", "listKnown") == true)
                .map(|r| format!("·　Pi {} 件", r.group("instance").len()))
                .unwrap_or_default()
        );
        let status = rows.and_then(|r| r.get("host", "connection").as_str());
        let mut detail = line()
            .flex_nowrap()
            .gap(px(14.))
            .child(
                div()
                    .size(px(48.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(theme::R_CARD))
                    .bg(p.raised)
                    .border_1()
                    .border_color(p.line)
                    .child(icon(
                        if caps["platform"] == "linux" {
                            "server"
                        } else {
                            "laptop"
                        },
                        22.,
                        p.ink2,
                    )),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        line()
                            .child(div().f(18., 26.).w6().child(host_label))
                            .child(p.chip(
                                if online { State::Done } else { State::Off },
                                connection(&h, rows),
                                None,
                            )),
                    )
                    .child(p.caption(format!("{summary}　·　{}", h.address)).mono()),
            );
        if h.needs_pairing || matches!(status, Some("auth_failed" | "revoked" | "invalid_token")) {
            detail =
                detail.child(self.nav_button(n, "repair", "ペアリングし直す", Route::SetupPc, cx));
        } else if status == Some("offline")
            && let Some(conn) = conn.clone()
        {
            detail = detail.child(
                Button::new("retry-now")
                    .label("今すぐ再接続")
                    .on_click(move |_, _, _| conn.retry_now()),
            );
        }
        let login = p
            .group()
            .child(
                setting_row(
                    p,
                    "プロバイダー",
                    "専用の Pi でログイン状態を確認し、認証情報を設定します。",
                )
                .child(
                    self.nav_button(
                        n,
                        "providers",
                        "ログインの管理",
                        Route::Providers(id.clone()),
                        cx,
                    )
                    .small()
                    .disabled(!online || !provider_supported(caps)),
                ),
            )
            .child(p.separator())
            .child(
                setting_row(
                    p,
                    "GitHub　gh",
                    github_status(if online { &m.github } else { &Value::Null }),
                )
                .when(
                    gh && m.github["installed"] == true && m.github["loggedIn"] == false,
                    |r| {
                        r.child(
                            Button::new("copy-gh-login")
                                .small()
                                .lead("copy")
                                .label("gh auth login")
                                .on_click(|_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        "gh auth login".into(),
                                    ))
                                }),
                        )
                    },
                )
                .child(
                    self.nav_button(n, "refresh-machine", "再確認", Route::Machine(id), cx)
                        .small()
                        .quiet()
                        .disabled(m.busy),
                ),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(22.))
            .child(detail)
            .child(maint)
            .child(section("ログイン", p).child(login))
            .child(section("ペアリング済みの端末", p).child(devices))
            .child(
                setting_row(
                    p,
                    "このマシンを削除",
                    "PC 側のこの端末の登録を取り消してから、手元の接続情報と下書きを消します。",
                )
                .child(button("削除…", None, None)),
            )
    }
    fn confirm_machine(
        &mut self,
        n: &Navigation,
        target: Host,
        decision: Decision,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.hosts.contains(&target) {
            self.navigate(n, Route::Settings, cx);
            return;
        }
        n.update(cx, |s, _| {
            s.machine.busy = true;
            s.note = "操作結果を確認中…".into();
        });
        match decision {
            Decision::Host(confirm) => self.page_task(
                n,
                w,
                cx,
                async move |_| confirm.confirm().await,
                |_, n, r, _, cx| {
                    n.update(cx, |s, _| {
                        s.machine = Default::default();
                        s.note = match r {
                            Ok(v) => match v["to"].as_str() {
                                Some(to) if Some(to) == v["from"].as_str() => "版は変わりませんでした。".into(),
                                Some(to) => format!("{to} に更新しました。実行中の各 Pi で /reload を実行してください。"),
                                None => "PC が操作を受け付けました。".into(),
                            },
                            Err(_) => {
                                "操作結果は不明です。再実行する前に状態を確認してください。".into()
                            }
                        };
                    });
                },
            ),
            Decision::Remove(connection) => {
                n.update(cx, |s, _| s.machine.removing = true);
                let core = self.core.clone();
                let nav = n.clone();
                let generation = nav.read(cx).generation.clone();
                // Dispatch can outlive this screen. Reconcile storage even if the user navigated away.
                cx.spawn(async move |app, cx| {
                    let (id, device) = (target.id.clone(), target.device_id.clone());
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            match connection {
                                Some(conn) => core.revoke_and_forget(conn, id, device).await,
                                None => core.forget_device(id, device).map(|_| true),
                            }
                        })
                        .await;
                    let _ = app.update(cx, |app, cx| {
                        let same = nav.read(cx).route == Route::Machine(target.id.clone())
                            && Arc::ptr_eq(&generation, &nav.read(cx).generation);
                        match result {
                            Ok(true) => {
                                if same {
                                    app.navigate(&nav, Route::Settings, cx);
                                }
                                app.removed(&target, cx);
                            }
                            Ok(false) | Err(Error::OutcomeUnknown) if same && app.hosts.contains(&target) => {
                                nav.update(cx, |s, _| {
                                    s.machine.removing = false;
                                    s.machine.busy = false;
                                    s.note.clear();
                                    let reason = if result.is_err() {
                                        "取消の結果を確認できません。取り消し済みの可能性があります。PC の端末一覧で確かめてください。"
                                    } else {
                                        "PC 側の登録を取り消せませんでした。"
                                    };
                                    s.machine.pending = Some((
                                        target.clone(),
                                        format!("{reason}\n{LOCAL_WARNING}"),
                                        Decision::Remove(None),
                                    ));
                                });
                            }
                            Err(_) if same => {
                                nav.update(cx, |s, _| {
                                    s.machine.removing = false;
                                    s.machine.busy = false;
                                    s.note =
                                        "削除結果を確認できません。登録一覧を読み直してください。"
                                            .into();
                                });
                            }
                            _ => {}
                        }
                        cx.notify();
                    });
                })
                .detach();
                cx.notify();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{provider_supported, stale_machine_note};
    #[test]
    fn revoked_device_needs_registration_not_a_resend() {
        assert_eq!(
            stale_machine_note(false, Some("revoked")),
            "この端末の登録が取り消されました。登録し直してください。"
        );
        assert!(stale_machine_note(false, Some("auth_failed")).contains("接続先"));
        assert!(stale_machine_note(false, Some("invalid_token")).contains("登録し直し"));
        assert!(stale_machine_note(true, None).contains("登録し直し"));
    }

    #[test]
    fn provider_login_needs_both_capabilities() {
        for session in [false, true] {
            for provider in [false, true] {
                assert_eq!(
                    provider_supported(
                        &serde_json::json!({"authSession":session,"providerAuth":provider})
                    ),
                    session && provider
                );
            }
        }
    }
    #[gpui::test]
    fn detail_opened_before_attach_loads_without_manual_refresh(cx: &mut gpui::TestAppContext) {
        use super::{Colors, Desktop, Machine, Route, Rows, settings::Nav};
        use gpui::AppContext;
        use pimate_core::{Item, Snapshot};
        use std::sync::Arc;
        let (_socket, h, core) = super::super::tests::test_host();
        cx.update(gpui_component::init);
        let (app, w) = cx.add_window_view(|w, cx| Desktop::new(core.clone(), w, cx));
        let nav = w.new(|_| Nav::default());
        w.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.hosts = vec![h.clone()];
                app.navigate(&nav, Route::Machine(h.id.clone()), cx);
                let render = |app: &mut Desktop,
                              window: &mut gpui::Window,
                              cx: &mut gpui::Context<Desktop>| {
                    let _ = app.machine_view(&nav, &Colors::new(false), &h.id, window, cx);
                };
                render(app, window, cx);
                assert!(nav.read(cx).page.is_none() && !nav.read(cx).machine.loaded);
                let (tx, _rx) = crate::Delivery::channel();
                let conn = core.connect(h.id.clone(), Arc::new(tx)).unwrap();
                let rows = Rows::snapshot(Snapshot {
                    revision: 1,
                    items: vec![Item {
                        position: 0,
                        collection: "host".into(),
                        id: "connection".into(),
                        json: "\"connected\"".into(),
                    }],
                });
                app.machines.insert(
                    h.id.clone(),
                    Machine {
                        registration: h.clone(),
                        conn,
                        rows,
                    },
                );
                render(app, window, cx);
                assert!(
                    nav.read(cx).page.as_ref().unwrap().visible(app) && nav.read(cx).machine.loaded
                );
                render(app, window, cx);
                assert_eq!(nav.read(cx).tasks.len(), 1);
            })
        });
    }
}
