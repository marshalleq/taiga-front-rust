use dioxus::prelude::*;

use crate::api::{self, WebNotification};

#[component]
pub fn Notifications() -> Element {
    let mut notifications =
        use_resource(move || async move { api::list_notifications(false).await });

    let mark_all_read = move |_| {
        spawn(async move {
            if api::mark_all_notifications_read().await.is_ok() {
                notifications.restart();
            }
        });
    };

    rsx! {
        div { class: "notifications-page",
            h1 { "Notifications" }
            button { onclick: mark_all_read, "Mark all as read" }
            match &*notifications.read() {
                Some(Ok(list)) => rsx! {
                    NotificationList {
                        notifications: list.clone(),
                        on_changed: move |_| { notifications.restart(); },
                    }
                },
                Some(Err(e)) => rsx! { p { class: "error", "{e}" } },
                None => rsx! { p { "Loading..." } },
            }
        }
    }
}

#[component]
fn NotificationList(notifications: Vec<WebNotification>, on_changed: EventHandler<()>) -> Element {
    if notifications.is_empty() {
        return rsx! { p { "No notifications." } };
    }
    rsx! {
        ul { class: "notification-list",
            for n in notifications {
                NotificationRow { notification: n, on_changed }
            }
        }
    }
}

#[component]
fn NotificationRow(notification: WebNotification, on_changed: EventHandler<()>) -> Element {
    let id = notification.id;
    let is_unread = notification.read.is_none();
    let mark_read = move |_| {
        spawn(async move {
            let _ = api::mark_notification_read(id).await;
            on_changed.call(());
        });
    };

    rsx! {
        li { class: if is_unread { "notification-unread" } else { "" },
            span { class: "event-type", "{notification.event_type}" }
            " \u{b7} {notification.created} "
            if is_unread {
                button { onclick: mark_read, "Mark as read" }
            }
        }
    }
}
