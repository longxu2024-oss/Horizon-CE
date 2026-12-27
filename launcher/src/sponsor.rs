//! 赞助：启动器自带一张微信收款码，点「赞助」时在启动器内弹窗显示。
//!
//! 收款码编译进程序（`launcher/sponsor.png`），不依赖网络，也不会因为
//! `links.json` 里的地址变了而消失：`sponsor` 的值是 [`LINK`] 这个标记时，
//! 各处的点击处理调用 [`request`]，启动器下一帧弹出收款码（`sponsor_screen`）。
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// 编译进来的收款码。
const IMAGE: &[u8] = include_bytes!("../sponsor.png");
/// `links.json` 里 `sponsor` 的取值：不是网址，而是这张内置的收款码。
pub const LINK: &str = "sponsor:qr";

/// 有一次点击还没被启动器取走。
static WANTED: AtomicBool = AtomicBool::new(false);

/// `url` 是不是这张内置的收款码。
pub fn is_local(url: &str) -> bool {
    url == LINK
}

/// 点击赞助：启动器在下一帧弹出收款码。
pub fn request() {
    WANTED.store(true, Ordering::Release);
}

/// 取走一次点击；没有就返回 `false`。
pub fn wanted() -> bool {
    WANTED.swap(false, Ordering::AcqRel)
}

/// 收款码在数据目录里的位置，内容不对（或还没有）时重写一次。
pub fn image() -> Option<PathBuf> {
    let path = crate::backend::data_dir().join("sponsor.png");
    if std::fs::read(&path).is_ok_and(|old| old == IMAGE) {
        return Some(path);
    }
    std::fs::write(&path, IMAGE).ok()?;
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_built_in_code_is_ours() {
        assert!(is_local(LINK));
        assert!(!is_local("https://example.com/sponsor"));
        assert!(!is_local(""));
    }

    #[test]
    fn a_click_is_handed_over_once() {
        while wanted() {}
        request();
        assert!(wanted());
        assert!(!wanted());
    }
}
