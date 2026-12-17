use super::{Notification, center};
use async_lock::OnceCell;
use block2::RcBlock;
use objc2::{rc::autoreleasepool, runtime::Bool};
use objc2_foundation::{NSBundle, NSError, NSString, NSUUID};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNUserNotificationCenter,
};
use std::io;

// currentNotificationCenter can abort outside an app bundle.
pub(crate) fn installed() -> bool {
    autoreleasepool(|_| {
        let id = NSBundle::mainBundle().bundleIdentifier();
        center::installed(id.map(|s| s.to_string()).as_deref())
    })
}

fn authorize() -> center::Completion {
    let (tx, rx) = async_channel::bounded(1);
    autoreleasepool(|_| {
        let callback = RcBlock::new(move |granted: Bool, error: *mut NSError| {
            let result = if !error.is_null() {
                Err(io::ErrorKind::Other)
            } else if granted.as_bool() {
                Ok(())
            } else {
                Err(io::ErrorKind::PermissionDenied)
            };
            let _sent = tx.try_send(result);
        });
        UNUserNotificationCenter::currentNotificationCenter()
            .requestAuthorizationWithOptions_completionHandler(
                UNAuthorizationOptions::Alert,
                &callback,
            );
    });
    rx
}

fn post(notice: &Notification) -> center::Completion {
    let (tx, rx) = async_channel::bounded(1);
    autoreleasepool(|_| {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&notice.title));
        content.setBody(&NSString::from_str(&notice.body));
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSUUID::UUID().UUIDString(),
            &content,
            None,
        );
        let callback = RcBlock::new(move |error: *mut NSError| {
            let result = if error.is_null() {
                Ok(())
            } else {
                Err(io::ErrorKind::Other)
            };
            let _sent = tx.try_send(result);
        });
        UNUserNotificationCenter::currentNotificationCenter()
            .addNotificationRequest_withCompletionHandler(&request, Some(&callback));
    });
    rx
}

pub(super) async fn send(notice: &Notification) -> io::Result<()> {
    static PERMISSION: OnceCell<Result<(), io::ErrorKind>> = OnceCell::new();
    if !installed() {
        return crate::unavailable::notify(notice);
    }
    center::deliver(&PERMISSION, authorize, || post(notice)).await
}

#[test]
fn unbundled_test_binary_refuses_before_requesting_permission() {
    assert!(!installed());
    let notice = Notification {
        key: "test".into(),
        title: "Test".into(),
        body: String::new(),
    };
    let error = super::notify(&notice).expect_err("bare test executable");
    assert_eq!(error.kind(), io::ErrorKind::Unsupported);
}
