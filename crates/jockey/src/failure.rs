//! 起動できない致命的な失敗。どの手順で失敗したかを添えて知らせる（APP-R-3、COD-ROP）。

use core::fmt;

#[derive(Debug)]
pub(crate) struct Failure {
    step: &'static str,
    source: windows::core::Error,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}：{}", self.step, self.source)
    }
}

/// `map_err(at("…"))` で失敗に手順の名前を付ける。
pub(crate) fn at(step: &'static str) -> impl FnOnce(windows::core::Error) -> Failure {
    move |source| Failure { step, source }
}
