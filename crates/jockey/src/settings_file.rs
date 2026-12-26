//! exe と同じフォルダの `jockey.ini` の読み書き（ADR-0008、APR-R-20、APR-R-22、APR-INV-11、NFR-4）。
//!
//! JocKey がファイルに触れるのはこのモジュールだけ（構成 10 節）。clippy.toml が `std::fs` を禁じているので Win32 で扱う。
//! 書くのは同じフォルダの `jockey.ini.tmp` と `jockey.ini` だけで、フォルダの外へは逃がさない。

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CREATE_ALWAYS, CreateFileW, DeleteFileW, FILE_ATTRIBUTE_NORMAL, FILE_GENERIC_READ,
    FILE_GENERIC_WRITE, FILE_SHARE_NONE, FILE_SHARE_READ, FlushFileBuffers, GetFileSizeEx,
    MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW, OPEN_EXISTING, ReadFile,
    WriteFile,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::core::{Error, Owned, PCWSTR, Result};

const NAME: &str = "jockey.ini";
const TEMPORARY: &str = "jockey.ini.tmp";

/// 起動時に読む。ファイルがなければ `None`（APR-R-22）。何も書かない。
pub(crate) fn read() -> Result<Option<Vec<u8>>> {
    let path = beside_exe(NAME)?;
    // SAFETY: 終端の 0 を持つパスで、読むだけに開く。
    let opened = unsafe {
        CreateFileW(
            PCWSTR(path.as_ptr()),
            FILE_GENERIC_READ.0,
            FILE_SHARE_READ,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    let file = match opened {
        Ok(handle) => owned(handle),
        Err(error) if error.code() == ERROR_FILE_NOT_FOUND.to_hresult() => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut size = 0i64;
    // SAFETY: 開いたファイルの大きさを読み、その大きさの書き込み先に読む。
    unsafe { GetFileSizeEx(*file, &mut size)? };
    let mut bytes = vec![0; usize::try_from(size).map_err(|_| Error::empty())?];
    let mut filled = 0;
    while filled < bytes.len() {
        let mut read = 0u32;
        // SAFETY: 開いたファイルから、残りの書き込み先に読む。
        unsafe { ReadFile(*file, Some(&mut bytes[filled..]), Some(&mut read), None)? };
        if read == 0 {
            break;
        }
        filled += read as usize;
    }
    bytes.truncate(filled);
    Ok(Some(bytes))
}

/// `document` を同じフォルダの `jockey.ini.tmp` に書いてから `jockey.ini` に置き換える。どこかで失敗したら
/// `jockey.ini.tmp` を消して失敗を返し、`jockey.ini` は前の内容のまま（APR-R-20、ADR-0008）。
pub(crate) fn write(document: &str) -> Result<()> {
    let target = beside_exe(NAME)?;
    let temporary = beside_exe(TEMPORARY)?;
    let written = write_through(&temporary, document.as_bytes()).and_then(|()| {
        // SAFETY: 終端の 0 を持つ同じフォルダの 2 つのパスで置き換える。
        unsafe {
            MoveFileExW(
                PCWSTR(temporary.as_ptr()),
                PCWSTR(target.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        }
    });
    if written.is_err() {
        // SAFETY: 終端の 0 を持つパスのファイルを消す（作れていなければ失敗が返るだけ）。
        let _ = unsafe { DeleteFileW(PCWSTR(temporary.as_ptr())) };
    }
    written
}

/// 作り直して（あれば上書きして）すべて書き、ディスクまで書き出してから閉じる。
fn write_through(path: &[u16], bytes: &[u8]) -> Result<()> {
    // SAFETY: 終端の 0 を持つパスで、書くために作る。
    let file = owned(unsafe {
        CreateFileW(
            PCWSTR(path.as_ptr()),
            FILE_GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )?
    });
    let mut rest = bytes;
    while !rest.is_empty() {
        let mut written = 0u32;
        // SAFETY: 開いたファイルに、残りのバイト列を書く。
        unsafe { WriteFile(*file, Some(rest), Some(&mut written), None)? };
        if written == 0 {
            return Err(Error::empty());
        }
        rest = &rest[written as usize..];
    }
    // SAFETY: 開いたファイルの書き込みをディスクまで書き出す。
    unsafe { FlushFileBuffers(*file) }
}

fn owned(handle: HANDLE) -> Owned<HANDLE> {
    // SAFETY: CreateFileW が返した、ほかに持ち主のないハンドル。落とすと閉じる。
    unsafe { Owned::new(handle) }
}

/// exe と同じフォルダの `name` の、終端の 0 を持つパス。カレントディレクトリは使わない（ADR-0008）。
fn beside_exe(name: &str) -> Result<Vec<u16>> {
    let mut buffer = vec![0u16; 260];
    let length = loop {
        // SAFETY: 自分の exe のパスを、大きさを渡した書き込み先に読む。
        let length = unsafe { GetModuleFileNameW(None, &mut buffer) } as usize;
        if length == 0 {
            return Err(Error::from_thread());
        }
        if length < buffer.len() {
            break length;
        }
        // 切り詰められた。長いパス（\\?\ を含む）のために広げて読み直す
        buffer.resize(buffer.len() * 2, 0);
    };
    let folder = buffer[..length]
        .iter()
        .rposition(|&unit| unit == u16::from(b'\\'))
        .ok_or_else(Error::empty)?;
    buffer.truncate(folder + 1);
    buffer.extend(name.encode_utf16().chain([0]));
    Ok(buffer)
}
