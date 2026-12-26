//! シナリオのテストの道具：`Engine` に時刻つきで入力を流し、表示列を読む。
#![allow(dead_code, unreachable_pub)]

use jockey_app::settings_doc::{self, Settings};
use jockey_app::{
    DoubleClickSpec, Effect, Engine, Event, Key, KeyEvent, MainKey, Millis, Modifier, MouseButton,
    MouseInput, NamedKey, Point, PressedButtons, SaveFailed, Side, Span, SystemInfo, UiCommand,
    WheelDirection,
};

pub const CTRL: Key = Key::Modifier(Modifier::Ctrl, Side::Left);
pub const RIGHT_CTRL: Key = Key::Modifier(Modifier::Ctrl, Side::Right);
pub const SHIFT: Key = Key::Modifier(Modifier::Shift, Side::Left);
pub const ALT: Key = Key::Modifier(Modifier::Alt, Side::Left);
pub const WIN: Key = Key::Modifier(Modifier::Win, Side::Left);
pub const ENTER: Key = Key::Main(MainKey::Named(NamedKey::Enter));
pub const ARROW_RIGHT: Key = Key::Main(MainKey::Named(NamedKey::ArrowRight));
pub const TAB: Key = Key::Main(MainKey::Named(NamedKey::Tab));

/// 文字キー。`cap` はキーの名前（英字はどちらの大小でもよい）。
pub fn ch(cap: char) -> Key {
    Key::Main(MainKey::character(cap))
}

pub fn named(key: NamedKey) -> Key {
    Key::Main(MainKey::Named(key))
}

/// 動かしている JocKey。時刻は 0 から始まり、操作ごとに 1 ms 進む。
pub struct Run {
    pub engine: Engine,
    pub now: u64,
    pub effects: Vec<Effect>,
}

impl Run {
    /// 起動しただけ（押下の取り直し待ち）。設定ファイルはない。
    pub fn launched() -> Self {
        Self::launched_with(None)
    }

    /// 設定ファイルの中身（`None` はファイルがない）を読んで起動しただけ。
    pub fn launched_with(file: Option<&str>) -> Self {
        let loaded = settings_doc::load(file.map(str::as_bytes));
        let (engine, effects) = Engine::new(loaded, Millis::from_ms(0));
        Self {
            engine,
            now: 0,
            effects,
        }
    }

    /// 起動し、何も押していない一覧が届いた状態（Background：表示停止していない）。
    pub fn started() -> Self {
        Self::launched().snapshot([])
    }

    /// 押されているキーの一覧が届く（ボタンは押されていない）。
    pub fn snapshot(self, keys: impl IntoIterator<Item = Key>) -> Self {
        self.snapshot_with(keys, [])
    }

    /// 押されているキーとボタンの一覧が届く。
    pub fn snapshot_with(
        self,
        keys: impl IntoIterator<Item = Key>,
        buttons: impl IntoIterator<Item = MouseButton>,
    ) -> Self {
        self.send(Event::Pressed {
            keys: keys.into_iter().collect(),
            buttons: buttons.into_iter().collect::<PressedButtons>(),
        })
    }

    /// トレイメニューで「一時停止」を選ぶ。
    pub fn toggle_pause(self) -> Self {
        self.send(Event::Ui(UiCommand::TogglePause))
    }

    /// トレイメニューの「設定」か、二重起動の知らせ。
    pub fn open_settings(self) -> Self {
        self.send(Event::Ui(UiCommand::OpenSettings))
    }

    /// 設定ウィンドウの「閉じる」・Esc・閉じるボタン。
    pub fn close_settings(self) -> Self {
        self.send(Event::Ui(UiCommand::CloseSettings))
    }

    /// 設定ウィンドウで値を変え、書くよう求められたら書けたと返す。`effects` は両方の Effect。
    pub fn edit_settings(self, settings: Settings) -> Self {
        self.edit_with(settings, Ok(()))
    }

    /// 設定ウィンドウで値を変え、書くよう求められたら書けなかったと返す。`effects` は両方の Effect。
    pub fn edit_settings_unsaved(self, settings: Settings) -> Self {
        self.edit_with(settings, Err(SaveFailed))
    }

    fn edit_with(self, settings: Settings, result: Result<(), SaveFailed>) -> Self {
        let run = self.send(Event::Ui(UiCommand::EditSettings(settings)));
        if run.written().is_none() {
            return run;
        }
        let written = run.effects.clone();
        let mut run = run.send(Event::SaveDone(result));
        run.effects.splice(0..0, written);
        run
    }

    /// 直前の操作で書くよう求めた設定ファイルの中身。
    pub fn written(&self) -> Option<&str> {
        self.effects.iter().find_map(|effect| match effect {
            Effect::WriteSettings(text) => Some(text.as_str()),
            _ => None,
        })
    }

    /// 一時停止を解除し、何も押していない一覧が届く。
    pub fn resume(self) -> Self {
        self.toggle_pause().snapshot([])
    }

    /// 入力の取りこぼしを知らせる。
    pub fn lose_input(self) -> Self {
        self.send(Event::InputLost)
    }

    /// ダブルクリックの判定の値（間隔 ms、矩形の幅・高さ）を渡す。
    pub fn double_click_spec(self, interval: u64, width: u32, height: u32) -> Self {
        let double_click = DoubleClickSpec::new(Span::from_ms(interval), width, height);
        self.send(Event::System(SystemInfo { double_click }))
    }

    pub fn is_paused(&self) -> bool {
        self.engine.is_paused()
    }

    pub fn send(mut self, event: Event) -> Self {
        self.now += 1;
        self.effects = self.engine.handle(event, Millis::from_ms(self.now));
        self
    }

    /// 押す。`typed` はそのとき入力される文字（Shell が配列・Shift・Caps Lock から求める。Shift の有無によらず同じとする）。
    pub fn down(self, key: Key, typed: Option<char>) -> Self {
        self.send(Event::Key(KeyEvent::down(key, typed, typed)))
    }

    /// 文字キーを押す。`plain`・`shifted` は Shift なし・ありで入力される文字（Shift の有無が後で変わるとき）。
    pub fn type_down_both(self, key: Key, plain: char, shifted: char) -> Self {
        self.send(Event::Key(KeyEvent::down(key, Some(plain), Some(shifted))))
    }

    /// 修飾キーや名前のキーを押す（入力される文字はない）。
    pub fn press(self, key: Key) -> Self {
        self.down(key, None)
    }

    /// 文字キーを押す。
    pub fn type_down(self, key: Key, typed: char) -> Self {
        self.down(key, Some(typed))
    }

    pub fn up(self, key: Key) -> Self {
        self.send(Event::Key(KeyEvent::up(key)))
    }

    /// 文字キーを押して離す。
    pub fn tap_char(self, key: Key, typed: char) -> Self {
        self.type_down(key, typed).up(key)
    }

    /// 名前のキーを押して離す。
    pub fn tap(self, key: Key) -> Self {
        self.press(key).up(key)
    }

    /// 画面の原点でボタンを押す。
    pub fn mouse_down(self, button: MouseButton) -> Self {
        self.mouse_down_at(button, 0, 0)
    }

    pub fn mouse_down_at(self, button: MouseButton, x: i32, y: i32) -> Self {
        self.send(Event::Mouse(MouseInput::ButtonDown(
            button,
            Point::new(x, y),
        )))
    }

    pub fn mouse_up(self, button: MouseButton) -> Self {
        self.send(Event::Mouse(MouseInput::ButtonUp(button)))
    }

    pub fn click(self, button: MouseButton) -> Self {
        self.mouse_down(button).mouse_up(button)
    }

    pub fn wheel(self, direction: WheelDirection) -> Self {
        self.send(Event::Mouse(MouseInput::Wheel(direction)))
    }

    /// 時間を進め、その時刻に Tick を届ける。
    pub fn wait(mut self, ms: u64) -> Self {
        self.now += ms - 1;
        self.send(Event::Tick)
    }

    /// 見えている項目の表記（古い順）。
    pub fn texts(&self) -> Vec<String> {
        self.engine
            .frame(Millis::from_ms(self.now))
            .items
            .into_iter()
            .map(|item| item.text)
            .collect()
    }

    /// 見えている項目の不透明度（古い順）。
    pub fn opacities(&self) -> Vec<f32> {
        self.engine
            .frame(Millis::from_ms(self.now))
            .items
            .into_iter()
            .map(|item| item.opacity)
            .collect()
    }

    pub fn deadline(&self) -> Option<u64> {
        self.engine
            .next_deadline(Millis::from_ms(self.now))
            .map(Millis::as_ms)
    }

    /// 表記の異なる項目を `n` 個表示させる（「1」〜「n」）。
    pub fn fill(self, n: u32) -> Self {
        (1..=n).fold(self, |run, i| {
            let digit = char::from_digit(i, 10).unwrap();
            run.tap_char(ch(digit), digit)
        })
    }
}

pub fn strs(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}
