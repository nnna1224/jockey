//! TST-PBT：中心部分（`Engine`・設定の文書・配置）の不変条件を、任意の入力列で成り立つ性質として確かめる。
//! テスト名に要件 ID・不変条件 ID を入れる（TST-RT）。性質にしない不変条件とその理由は
//! `docs/requirements/traceability.md` の「性質のテストの扱い」。
//!
//! - 試行回数：proptest の既定（1 つの性質につき 256 回）。環境変数 `PROPTEST_CASES` で変える。
//!   例：`PROPTEST_CASES=10000 cargo test-core --test properties`
//! - 乱数の種：既定は実行ごとに変わる。環境変数 `PROPTEST_RNG_SEED`（u64）で固定でき、同じ種と試行回数なら
//!   同じ入力列を試す。例：`PROPTEST_RNG_SEED=12345 cargo test-core --test properties`
//! - 反例の再現：失敗すると、proptest が縮めた反例の種を `crates/jockey-app/proptest-regressions/properties.txt`
//!   に書く。このファイルはリポジトリに入れ、以後の実行では毎回、先にその種を試す。
//!
//! `Engine` の性質は、入力列と一緒に「物理的に押されているキー」と「`Engine` が押下を受け取ったキー」の
//! モデル（`Sim`）を進め、`Engine` の外から見える `Frame`・`Effect`・`next_deadline` と比べる。
//! 押下中の項目は、遠い未来の `Frame` に残る項目として見分ける（離した項目はそこでは消えている）。
//! 長押し（KEY-R-21）と残ったキー（KEY-R-22）の性質のために、モデルは押下中のキーごとに押した時刻と、
//! 残ったキーの待ちの起点になりうる時刻を持つ。項目ごとの起点は持たない（`Engine` の写しになるため）ので、
//! 押した時刻からは「起点はその時刻より前にならない」ことだけを使う。

use std::collections::{BTreeMap, BTreeSet};

use core::num::NonZeroU32;

use jockey_app::settings_doc::{self, Field, Loaded, Settings, Warning};
use jockey_app::{
    Anchor, AppearanceSettings, DoubleClickSpec, Effect, Engine, Event, FunctionKey, Key, KeyEvent,
    MainKey, Millis, Modifier, Monitor, MonitorId, MonitorLayout, MonitorRef, MouseButton,
    MouseInput, NamedKey, Notice, Point, PressedButtons, SaveFailed, Side, Size, Span, SystemInfo,
    TextSize, UiCommand, WheelDirection,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::FileFailurePersistence;

/// 同時表示数の上限（KEY-R-13）・表示時間とフェード（OV-R-4）・長押しのしきい値（OV-R-5）。R1 の固定値。
const CAPACITY: usize = 5;
const DISPLAY: u64 = 2000;
const FADE: u64 = 300;
const HOLD: u64 = 1000;
/// 押下中の項目だけが残る十分先の時刻までの長さ（表示時間とフェードより十分長い）。
const FAR: u64 = 10_000_000;

fn config() -> ProptestConfig {
    ProptestConfig::with_failure_persistence(FileFailurePersistence::Direct(
        "proptest-regressions/properties.txt",
    ))
}

// ---- 入力列の生成器 ----

fn main_key(main: MainKey) -> Key {
    Key::Main(main)
}

/// 修飾キー（左右）、文字キー、名前のキー（Tab を含む）、F キー。
fn keys() -> Vec<Key> {
    vec![
        Key::Modifier(Modifier::Ctrl, Side::Left),
        Key::Modifier(Modifier::Ctrl, Side::Right),
        Key::Modifier(Modifier::Shift, Side::Left),
        Key::Modifier(Modifier::Shift, Side::Right),
        Key::Modifier(Modifier::Alt, Side::Left),
        Key::Modifier(Modifier::Win, Side::Left),
        main_key(MainKey::character('A')),
        main_key(MainKey::character('B')),
        main_key(MainKey::character('C')),
        main_key(MainKey::Named(NamedKey::Tab)),
        main_key(MainKey::Named(NamedKey::Enter)),
        main_key(MainKey::Function(FunctionKey::new(1).unwrap())),
    ]
}

const BUTTONS: [MouseButton; 5] = [
    MouseButton::Left,
    MouseButton::Right,
    MouseButton::Middle,
    MouseButton::X1,
    MouseButton::X2,
];

const ANCHORS: [Anchor; 4] = [
    Anchor::TopLeft,
    Anchor::TopRight,
    Anchor::BottomLeft,
    Anchor::BottomRight,
];

#[derive(Clone, Debug)]
enum Step {
    /// 押す。物理的に押されていればオートリピート。
    Down(Key),
    /// 離す。押していなければ押すのない離す。
    Up(Key),
    /// 物理的に押したが押すが届かない（Alt+Tab の Tab のように Windows が先に取る）。
    Swallow(Key),
    MouseDown(MouseButton, i32, i32),
    MouseUp(MouseButton),
    Wheel(WheelDirection),
    /// 押下の一覧（物理的に押されているもの）。`back` ms 前に作ったもの。
    Snapshot {
        back: u64,
    },
    /// 物理的な押下が黙って変わり（取りこぼし）、`InputLost` が届く。
    Lost(Vec<Key>, Vec<MouseButton>),
    Tick,
    TogglePause,
    SetPaused(bool),
    OpenSettings,
    CloseSettings,
    /// 設定ウィンドウで値を変える。書くよう求められたら、書けたか（`true`）を返す。
    Edit(Settings, bool),
    System(u64, u32, u32),
}

/// 1 操作：時間を `delta` 進め、`tick_first` なら先に同じ時刻の Tick を届け、`step` を行う。
/// `peek` は離した項目の表記を見比べる先の時刻までの長さ。
#[derive(Clone, Debug)]
struct Op {
    delta: u64,
    tick_first: bool,
    peek: u64,
    step: Step,
}

/// 時刻の進み：同時・少し・しきい値（ダブルクリック 500 ms・長押し 1.0 秒・表示時間 2.0 秒・フェード後 2.3 秒）の前後・長く。
fn delta() -> impl Strategy<Value = u64> {
    prop_oneof![
        Just(0u64),
        1..50u64,
        select(vec![
            499u64, 500, 501, 999, 1000, 1001, 1999, 2000, 2001, 2299, 2300, 2301
        ]),
        0..5000u64,
    ]
}

fn monitor_id(id: &str) -> MonitorId {
    MonitorId::new(id).unwrap()
}

/// `Engine` に渡す設定（モニタは少数の候補から）。
fn small_settings() -> impl Strategy<Value = Settings> {
    let monitor = select(vec![
        MonitorRef::Primary,
        MonitorRef::Monitor(monitor_id(r"\\.\DISPLAY1")),
        MonitorRef::Monitor(monitor_id("x")),
    ]);
    let size = prop_oneof![
        select(vec![TextSize::MIN, 24, TextSize::MAX]),
        TextSize::MIN..=TextSize::MAX
    ];
    (monitor, select(ANCHORS.to_vec()), size).prop_map(|(monitor, anchor, size)| Settings {
        appearance: AppearanceSettings {
            monitor,
            anchor,
            text_size: TextSize::new(size).unwrap(),
        },
    })
}

fn step() -> impl Strategy<Value = Step> {
    let key = || select(keys());
    let button = || select(BUTTONS.to_vec());
    let wheel = select(vec![
        WheelDirection::Up,
        WheelDirection::Down,
        WheelDirection::Left,
        WheelDirection::Right,
    ]);
    prop_oneof![
        6 => key().prop_map(Step::Down),
        6 => key().prop_map(Step::Up),
        1 => key().prop_map(Step::Swallow),
        3 => (button(), -3..=3i32, -3..=3i32).prop_map(|(b, x, y)| Step::MouseDown(b, x, y)),
        3 => button().prop_map(Step::MouseUp),
        1 => wheel.prop_map(Step::Wheel),
        2 => prop_oneof![Just(0u64), 1..50u64].prop_map(|back| Step::Snapshot { back }),
        1 => (vec(key(), 0..3), vec(button(), 0..2)).prop_map(|(k, b)| Step::Lost(k, b)),
        2 => Just(Step::Tick),
        1 => Just(Step::TogglePause),
        1 => any::<bool>().prop_map(Step::SetPaused),
        1 => Just(Step::OpenSettings),
        1 => Just(Step::CloseSettings),
        1 => (small_settings(), any::<bool>()).prop_map(|(s, ok)| Step::Edit(s, ok)),
        1 => (0..1000u64, 0..10u32, 0..10u32).prop_map(|(i, w, h)| Step::System(i, w, h)),
    ]
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    let op =
        (delta(), any::<bool>(), 0..2400u64, step()).prop_map(|(delta, tick_first, peek, step)| {
            Op {
                delta,
                tick_first,
                peek,
                step,
            }
        });
    vec(op, 0..150)
}

// ---- 表記の読み取り ----

type View = Vec<(String, f32)>;

fn view(engine: &Engine, at: u64) -> View {
    engine
        .frame(Millis::from_ms(at))
        .items
        .into_iter()
        .map(|item| (item.text, item.opacity))
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
enum MouseKind {
    Button(MouseButton),
    Wheel,
}

/// 項目の表記を読んだもの。
#[derive(Debug, Default)]
struct Parsed {
    modifiers: Vec<Modifier>,
    mains: Vec<Key>,
    mouse: Option<MouseKind>,
    /// 長押しの秒数（0.1 秒単位）。
    tenths: Option<u64>,
}

const MODIFIER_NAMES: [(Modifier, &str); 4] = [
    (Modifier::Ctrl, "Ctrl"),
    (Modifier::Shift, "Shift"),
    (Modifier::Alt, "Alt"),
    (Modifier::Win, "Win"),
];

fn modifier_name(modifier: Modifier) -> &'static str {
    MODIFIER_NAMES
        .iter()
        .find(|(m, _)| *m == modifier)
        .unwrap()
        .1
}

fn key_name(key: Key) -> String {
    match key {
        Key::Main(MainKey::Named(NamedKey::Tab)) => "Tab".into(),
        Key::Main(MainKey::Named(NamedKey::Enter)) => "Enter".into(),
        Key::Main(MainKey::Function(_)) => "F1".into(),
        Key::Main(main) => ['A', 'B', 'C']
            .into_iter()
            .find(|c| MainKey::character(*c) == main)
            .unwrap()
            .to_string(),
        Key::Modifier(modifier, _) => modifier_name(modifier).into(),
    }
}

fn click_name(button: MouseButton) -> &'static str {
    match button {
        MouseButton::Left => "左クリック",
        MouseButton::Right => "右クリック",
        MouseButton::Middle => "中クリック",
        MouseButton::X1 => "戻る",
        MouseButton::X2 => "進む",
    }
}

fn double_name(button: MouseButton) -> Option<&'static str> {
    match button {
        MouseButton::Left => Some("左ダブルクリック"),
        MouseButton::Right => Some("右ダブルクリック"),
        MouseButton::Middle => Some("中ダブルクリック"),
        MouseButton::X1 | MouseButton::X2 => None,
    }
}

fn wheel_name(direction: WheelDirection) -> &'static str {
    match direction {
        WheelDirection::Up => "ホイール↑",
        WheelDirection::Down => "ホイール↓",
        WheelDirection::Left => "ホイール←",
        WheelDirection::Right => "ホイール→",
    }
}

/// 修飾キーを Ctrl → Shift → Alt → Win の順に「 + 」でつなぎ、`last` を足した表記（KEY-R-5、MOU-R-5）。
fn combo(modifiers: &BTreeSet<Modifier>, last: &str) -> String {
    let mut parts: Vec<&str> = modifiers.iter().map(|m| modifier_name(*m)).collect();
    parts.push(last);
    parts.join(" + ")
}

fn strip_seconds(text: &str) -> &str {
    match text
        .strip_suffix('秒')
        .and_then(|rest| rest.rsplit_once(' '))
    {
        Some((base, _)) => base,
        None => text,
    }
}

fn parse(text: &str) -> Parsed {
    let base = strip_seconds(text);
    let tenths = (base != text).then(|| {
        let seconds = &text[base.len() + 1..text.len() - '秒'.len_utf8()];
        let (whole, tenth) = seconds.split_once('.').unwrap();
        assert_eq!(tenth.len(), 1, "{text}");
        whole.parse::<u64>().unwrap() * 10 + tenth.parse::<u64>().unwrap()
    });
    let mut parsed = Parsed {
        tenths,
        ..Parsed::default()
    };
    let tokens: Vec<&str> = base.split(" + ").collect();
    for token in &tokens {
        if let Some((modifier, _)) = MODIFIER_NAMES.iter().find(|(_, name)| name == token) {
            parsed.modifiers.push(*modifier);
        } else if let Some(button) = BUTTONS
            .into_iter()
            .find(|b| click_name(*b) == *token || double_name(*b) == Some(token))
        {
            parsed.mouse = Some(MouseKind::Button(button));
        } else if token.starts_with("ホイール") {
            parsed.mouse = Some(MouseKind::Wheel);
        } else if let Some(key) = keys()
            .into_iter()
            .find(|key| key_name(*key).eq_ignore_ascii_case(token) && matches!(key, Key::Main(_)))
        {
            parsed.mains.push(key);
        } else {
            panic!("読めない表記 {text:?}");
        }
    }
    // 修飾キーなしまたは Shift だけの文字キーは入力される文字（生成器は Shift なしを小文字、ありを大文字にする）
    if let [token] = tokens[..]
        && token.len() == 1
        && token.chars().all(|c| c.is_ascii_uppercase())
    {
        parsed.modifiers.push(Modifier::Shift);
    }
    parsed
}

fn modifiers_of(keys: &BTreeSet<Key>) -> BTreeSet<Modifier> {
    keys.iter()
        .filter_map(|key| match key {
            Key::Modifier(modifier, _) => Some(*modifier),
            Key::Main(_) => None,
        })
        .collect()
}

// ---- モデル ----

/// 操作の後で `Engine` に求めること（モデルから決まるもの）。
#[derive(Debug)]
enum Expect {
    /// とくになし。
    Any,
    /// 表示列の見た目は変わらず、描き直しも求めない。
    Unchanged,
    /// 表示列の項目と表記（秒数を除く）は変わらない（キーを離しても項目は増えず、表記も変わらない）。
    Kept,
    /// この `Effect` の列をちょうど返す。
    Effects(Vec<Effect>),
    /// 押すのない離すで、押して離した項目（表記）が最も新しい位置に足される（KEY-R-23）。
    Tap(String),
    /// ボタンの押下で、この表記のどれかのラベルがある（MOU-INV-3）。
    Press(Vec<String>),
    /// ホイールで、この表記のラベルが最も新しい位置に足される（MOU-R-11、MOU-INV-3）。
    Wheel(String),
    /// 設定ウィンドウで値を変えた。`Some` ならこの値を書くよう求め、書けたかの結果に応えて返す `Effect`。
    Edit(Option<(Settings, Vec<Effect>, Vec<Effect>)>),
}

/// Tick の結果（KEY-R-22 の残ったキーの項目を見るため）。
#[derive(Debug)]
struct TickSeen {
    at: u64,
    /// Tick で足された押下中の項目（残ったキーの項目）の、その時刻の表記。
    added: Option<String>,
    /// 足された項目のキーをすべて押し始めた時刻（最も遅いもの）。
    pressed_since: Option<u64>,
    /// 残ったキーの待ちの起点になりうる時刻（最後に待ちを確実に終えた後の、キーの離しと修飾キーの押し足し）。
    starts: Vec<u64>,
}

/// 1 操作の結果。
#[derive(Debug)]
struct Outcome {
    before: View,
    /// 操作の前の押下中の項目（遠い未来の `Frame`）と、それぞれのキーをすべて押し始めた時刻（最も遅いもの）。
    held_before: Vec<((String, f32), Option<u64>)>,
    after: View,
    effects: Vec<Effect>,
    expect: Expect,
    /// 見た目の比較に使える（時刻を戻した一覧でない）か。
    same_time: bool,
    /// キーかマウスの入力か（項目が 1 操作で高々 1 つ増える）。
    input: bool,
    /// `Engine` が新しい押下として受け取るキーの押下か（表示停止・取り直し待ち・オートリピート・離すまで
    /// 使わないキーでない）。
    fresh_press: bool,
    /// この操作で届けた Tick（先に届けたものと `Step::Tick`）。
    ticks: Vec<TickSeen>,
}

struct Sim {
    engine: Engine,
    now: u64,
    physical_keys: BTreeSet<Key>,
    physical_buttons: BTreeSet<MouseButton>,
    /// `Engine` が押下を受け取って追跡しているキー（`ModifierTracker` の `held` と `HeldKeys`）。
    tracked: BTreeSet<Key>,
    /// 追跡している通常キーを押した時刻と、追跡している修飾キーを（左右のどちらかで）押し始めた時刻。
    main_since: BTreeMap<Key, u64>,
    modifier_since: BTreeMap<Modifier, u64>,
    /// 残ったキーの待ちの起点になりうる時刻（KEY-R-22：キーの離し・修飾キーの押し足し）。待ちを確実に
    /// 終える操作（通常キーの押下、修飾キーを伴うマウス操作、表示停止、押下の取り直し、項目を足した）で空にする。
    leftover_starts: Vec<u64>,
    /// 離すまで使わないキー（`SuppressedKeys`）。
    suppressed: BTreeSet<Key>,
    /// 押下を受け取ったボタン（`ButtonState` が `Pressed`）。
    buttons: BTreeSet<MouseButton>,
    /// 起動か表示停止の後に、受け付けたボタンの押下があったか（なければダブルクリックの 1 回目がない。MOU-INV-6）。
    clicked_since_stop: bool,
    paused: bool,
    awaiting_since: Option<u64>,
    window_open: bool,
    effective: Settings,
}

impl Sim {
    fn new() -> Self {
        let (engine, effects) = Engine::new(Loaded::default(), Millis::from_ms(0));
        assert_eq!(effects, [Effect::RequestPressedSnapshot]);
        Self {
            engine,
            now: 0,
            physical_keys: BTreeSet::new(),
            physical_buttons: BTreeSet::new(),
            tracked: BTreeSet::new(),
            main_since: BTreeMap::new(),
            modifier_since: BTreeMap::new(),
            leftover_starts: Vec::new(),
            suppressed: BTreeSet::new(),
            buttons: BTreeSet::new(),
            clicked_since_stop: false,
            paused: false,
            awaiting_since: Some(0),
            window_open: false,
            effective: Settings::default(),
        }
    }

    fn handle_at(&mut self, event: Event, at: u64) -> Vec<Effect> {
        self.engine.handle(event, Millis::from_ms(at))
    }

    fn handle(&mut self, event: Event) -> Vec<Effect> {
        self.handle_at(event, self.now)
    }

    fn view(&self) -> View {
        view(&self.engine, self.now)
    }

    /// 押下中の項目（遠い未来の `Frame` に残る項目）。
    fn held(&self) -> View {
        view(&self.engine, self.now + FAR)
    }

    /// キー・ボタンの押下と離しを受け付けるか（表示停止中でも取り直し待ちでもない）。
    fn accepting(&self) -> bool {
        !self.paused && self.awaiting_since.is_none()
    }

    /// 項目の表記にあるキーをすべて押し始めた時刻（最も遅いもの）。キーの項目でないか、追跡していない
    /// キーを含むなら `None`。
    fn pressed_since(&self, text: &str) -> Option<u64> {
        let parsed = parse(text);
        if parsed.mouse.is_some() {
            return None;
        }
        let modifiers = parsed
            .modifiers
            .iter()
            .map(|m| self.modifier_since.get(m).copied());
        let mains = parsed.mains.iter().map(|k| self.main_since.get(k).copied());
        modifiers
            .chain(mains)
            .try_fold(None, |latest: Option<u64>, since| {
                since.map(|since| Some(latest.map_or(since, |l| l.max(since))))
            })?
    }

    /// 追跡しているキーに合わせて押した時刻を足し・外す（足すのは今押したキーだけ）。
    fn sync_since(&mut self) {
        let now = self.now;
        let modifiers = modifiers_of(&self.tracked);
        self.modifier_since.retain(|m, _| modifiers.contains(m));
        for modifier in modifiers {
            self.modifier_since.entry(modifier).or_insert(now);
        }
        let mains: BTreeSet<Key> = self
            .tracked
            .iter()
            .copied()
            .filter(|key| matches!(key, Key::Main(_)))
            .collect();
        self.main_since.retain(|key, _| mains.contains(key));
        for key in mains {
            self.main_since.entry(key).or_insert(now);
        }
    }

    /// Tick を届け、足された押下中の項目（残ったキーの項目）を見る。
    fn tick(&mut self) -> (Vec<Effect>, TickSeen) {
        let held = self.held();
        let effects = self.handle(Event::Tick);
        let after = self.held();
        let grew = after.len() > held.len()
            || after.last().map(|(t, _)| strip_seconds(t))
                != held.last().map(|(t, _)| strip_seconds(t));
        let added = grew.then(|| self.view().last().unwrap().0.clone());
        let seen = TickSeen {
            at: self.now,
            pressed_since: added.as_deref().and_then(|text| self.pressed_since(text)),
            added,
            starts: self.leftover_starts.clone(),
        };
        if seen.added.is_some() {
            self.leftover_starts.clear();
        }
        (effects, seen)
    }

    fn enter_pause(&mut self) -> Vec<Effect> {
        self.paused = true;
        self.tracked.clear();
        self.suppressed.clear();
        self.buttons.clear();
        self.leftover_starts.clear();
        self.clicked_since_stop = false;
        vec![Effect::Redraw]
    }

    fn leave_pause(&mut self) -> Vec<Effect> {
        self.paused = false;
        self.awaiting_since = Some(self.now);
        vec![Effect::RequestPressedSnapshot]
    }

    fn step(&mut self, op: &Op) -> Outcome {
        self.now += op.delta;
        let mut ticks = Vec::new();
        if op.tick_first {
            ticks.push(self.tick().1);
        }
        let before = self.view();
        let held_before = self
            .held()
            .into_iter()
            .map(|item| {
                let since = self.pressed_since(&item.0);
                (item, since)
            })
            .collect();
        let accepting = self.accepting();
        let mut same_time = true;
        let mut input = true;
        let mut fresh_press = false;
        // 先に Tick を届けていなければ、キーの入力の前に残ったキーの項目が足されうる（KEY-R-22）
        let unchanged_if = |ignored: bool| {
            if ignored && (op.tick_first || !accepting) {
                Expect::Unchanged
            } else {
                Expect::Any
            }
        };
        let (effects, expect) = match &op.step {
            Step::Down(key) => {
                let key = *key;
                let repeat = self.tracked.contains(&key)
                    || self.suppressed.contains(&key)
                    || matches!(key, Key::Modifier(m, _) if modifiers_of(&self.tracked).contains(&m));
                self.physical_keys.insert(key);
                if accepting && !self.suppressed.contains(&key) {
                    self.tracked.insert(key);
                }
                fresh_press = accepting && !repeat;
                if fresh_press {
                    match key {
                        Key::Main(_) => self.leftover_starts.clear(),
                        Key::Modifier(..) => self.leftover_starts.push(self.now),
                    }
                }
                let typed = |upper: bool| {
                    let name = key_name(key);
                    (name.len() == 1 && matches!(key, Key::Main(MainKey::Character(_)))).then(
                        || {
                            let c = name.chars().next().unwrap();
                            if upper { c } else { c.to_ascii_lowercase() }
                        },
                    )
                };
                let effects =
                    self.handle(Event::Key(KeyEvent::down(key, typed(false), typed(true))));
                (effects, unchanged_if(!accepting || repeat))
            }
            Step::Up(key) => {
                let key = *key;
                let was_suppressed = self.suppressed.contains(&key);
                let was_tracked = self.tracked.contains(&key);
                let modifiers = modifiers_of(&self.tracked);
                self.physical_keys.remove(&key);
                if accepting && !self.suppressed.remove(&key) {
                    self.tracked.remove(&key);
                }
                if accepting && !was_suppressed {
                    self.leftover_starts.push(self.now);
                }
                let effects = self.handle(Event::Key(KeyEvent::up(key)));
                let unpressed_main = matches!(key, Key::Main(_)) && !was_tracked && !was_suppressed;
                let ignored =
                    !accepting || was_suppressed || (unpressed_main && modifiers.is_empty());
                let expect =
                    if accepting && op.tick_first && unpressed_main && !modifiers.is_empty() {
                        Expect::Tap(combo(&modifiers, &key_name(key)))
                    } else if !ignored && op.tick_first {
                        Expect::Kept
                    } else {
                        unchanged_if(ignored)
                    };
                (effects, expect)
            }
            Step::Swallow(key) => {
                self.physical_keys.insert(*key);
                (Vec::new(), Expect::Unchanged)
            }
            Step::MouseDown(button, x, y) => {
                self.physical_buttons.insert(*button);
                let modifiers = modifiers_of(&self.tracked);
                // 起動か表示停止の後の最初の押下は、ダブルクリックにならない（MOU-INV-6）
                let first = !self.clicked_since_stop;
                if accepting {
                    self.buttons.insert(*button);
                    self.clicked_since_stop = true;
                }
                let effects = self.handle(Event::Mouse(MouseInput::ButtonDown(
                    *button,
                    Point::new(*x, *y),
                )));
                if effects.contains(&Effect::Redraw) && !modifiers.is_empty() {
                    self.leftover_starts.clear();
                }
                let expect = if accepting {
                    let double = double_name(*button).filter(|_| !first);
                    Expect::Press(
                        [Some(click_name(*button)), double]
                            .into_iter()
                            .flatten()
                            .map(|name| combo(&modifiers, name))
                            .collect(),
                    )
                } else {
                    Expect::Unchanged
                };
                (effects, expect)
            }
            Step::MouseUp(button) => {
                self.physical_buttons.remove(button);
                let known = self.buttons.contains(button);
                if accepting {
                    self.buttons.remove(button);
                }
                let effects = self.handle(Event::Mouse(MouseInput::ButtonUp(*button)));
                // 押下を受け取っていないボタンの離しは何もしない（MOU-INV-9）。受け取っていれば離すだけ
                let expect = if accepting && known {
                    Expect::Any
                } else {
                    Expect::Unchanged
                };
                (effects, expect)
            }
            Step::Wheel(direction) => {
                let modifiers = modifiers_of(&self.tracked);
                let effects = self.handle(Event::Mouse(MouseInput::Wheel(*direction)));
                if effects.contains(&Effect::Redraw) && !modifiers.is_empty() {
                    self.leftover_starts.clear();
                }
                let expect = if self.paused {
                    Expect::Unchanged
                } else {
                    Expect::Wheel(combo(&modifiers, wheel_name(*direction)))
                };
                (effects, expect)
            }
            Step::Snapshot { back } => {
                input = false;
                let made = self.now.saturating_sub(*back);
                same_time = made == self.now;
                let keys = self.physical_keys.iter().copied().collect();
                let buttons = self
                    .physical_buttons
                    .iter()
                    .copied()
                    .collect::<PressedButtons>();
                let effects = self.handle_at(Event::Pressed { keys, buttons }, made);
                if !self.paused && self.awaiting_since.is_some_and(|since| made >= since) {
                    self.awaiting_since = None;
                    self.leftover_starts.clear();
                    self.suppressed = self
                        .physical_keys
                        .difference(&self.tracked)
                        .copied()
                        .collect();
                    self.tracked = self
                        .tracked
                        .intersection(&self.physical_keys)
                        .copied()
                        .collect();
                    self.buttons = self
                        .buttons
                        .intersection(&self.physical_buttons)
                        .copied()
                        .collect();
                }
                // 離したとみなした項目は一覧の時刻で離すだけ（見た目は変わらない）
                (
                    effects,
                    if same_time {
                        Expect::Unchanged
                    } else {
                        Expect::Effects(Vec::new())
                    },
                )
            }
            Step::Lost(keys, buttons) => {
                input = false;
                for key in keys {
                    if !self.physical_keys.remove(key) {
                        self.physical_keys.insert(*key);
                    }
                }
                for button in buttons {
                    if !self.physical_buttons.remove(button) {
                        self.physical_buttons.insert(*button);
                    }
                }
                let effects = self.handle(Event::InputLost);
                let expected = if self.paused {
                    Vec::new()
                } else {
                    self.awaiting_since = Some(self.now);
                    // 取りこぼしの間の押し続けは分からないので、残ったキーの待ちはやめる（KEY-INV-20）
                    self.leftover_starts.clear();
                    vec![Effect::RequestPressedSnapshot]
                };
                assert_eq!(self.view(), before, "InputLost は表示を変えない");
                (effects, Expect::Effects(expected))
            }
            Step::Tick => {
                input = false;
                let (effects, seen) = self.tick();
                ticks.push(seen);
                (effects, Expect::Any)
            }
            Step::TogglePause => {
                input = false;
                let effects = self.handle(Event::Ui(UiCommand::TogglePause));
                let expected = if self.paused {
                    self.leave_pause()
                } else {
                    self.enter_pause()
                };
                (effects, Expect::Effects(expected))
            }
            Step::SetPaused(paused) => {
                input = false;
                let effects = self.handle(Event::Ui(UiCommand::SetPaused(*paused)));
                let expected = match (self.paused, *paused) {
                    (false, true) => self.enter_pause(),
                    (true, false) => self.leave_pause(),
                    _ => Vec::new(),
                };
                (effects, Expect::Effects(expected))
            }
            Step::OpenSettings => {
                input = false;
                let effects = self.handle(Event::Ui(UiCommand::OpenSettings));
                let expected = if std::mem::replace(&mut self.window_open, true) {
                    Effect::FocusSettings
                } else {
                    Effect::OpenSettings(self.effective.clone())
                };
                (effects, Expect::Effects(vec![expected]))
            }
            Step::CloseSettings => {
                input = false;
                let effects = self.handle(Event::Ui(UiCommand::CloseSettings));
                let expected = if std::mem::replace(&mut self.window_open, false) {
                    vec![Effect::CloseSettings]
                } else {
                    Vec::new()
                };
                (effects, Expect::Effects(expected))
            }
            Step::Edit(settings, saved) => {
                input = false;
                let effects = self.handle(Event::Ui(UiCommand::EditSettings(settings.clone())));
                let applies = self.window_open && *settings != self.effective;
                let expect = if applies {
                    self.effective = settings.clone();
                    let result = if *saved { Ok(()) } else { Err(SaveFailed) };
                    let save_effects = self.handle(Event::SaveDone(result));
                    let expected_save = if *saved {
                        Vec::new()
                    } else {
                        vec![Effect::Notify(Notice::SaveFailed)]
                    };
                    Expect::Edit(Some((settings.clone(), save_effects, expected_save)))
                } else {
                    Expect::Edit(None)
                };
                (effects, expect)
            }
            Step::System(interval, width, height) => {
                input = false;
                let double_click = DoubleClickSpec::new(Span::from_ms(*interval), *width, *height);
                let effects = self.handle(Event::System(SystemInfo { double_click }));
                (effects, Expect::Effects(Vec::new()))
            }
        };
        self.sync_since();
        Outcome {
            before,
            held_before,
            after: self.view(),
            effects,
            expect,
            same_time,
            input,
            fresh_press,
            ticks,
        }
    }

    /// すべてのキーとボタンを離し、取り直し待ちなら何も押していない一覧を届け、期限ごとに Tick を届ける。
    fn drain(&mut self) {
        for key in std::mem::take(&mut self.physical_keys) {
            self.handle(Event::Key(KeyEvent::up(key)));
        }
        for button in std::mem::take(&mut self.physical_buttons) {
            self.handle(Event::Mouse(MouseInput::ButtonUp(button)));
        }
        self.handle(Event::Pressed {
            keys: [].into_iter().collect(),
            buttons: PressedButtons::default(),
        });
        let mut ticks = 0;
        while let Some(deadline) = self.engine.next_deadline(Millis::from_ms(self.now)) {
            assert!(ticks < 1000, "期限が尽きない");
            self.now = self.now.max(deadline.as_ms());
            self.handle(Event::Tick);
            ticks += 1;
        }
    }
}

/// 入力列を流し、操作ごとに `check` を呼ぶ。
fn run(ops: &[Op], mut check: impl FnMut(&Sim, &Op, &Outcome)) -> Sim {
    let mut sim = Sim::new();
    for op in ops {
        let outcome = sim.step(op);
        check(&sim, op, &outcome);
    }
    sim
}

fn stripped(view: &View) -> Vec<&str> {
    view.iter().map(|(text, _)| strip_seconds(text)).collect()
}

/// 押下中の項目（遠い未来の `Frame` に残るもの）それぞれの、`view` の中の位置。押下中の項目は消えず
/// 不透明度 1 なので、`view` の不透明度 1 の項目の部分列として同じ順に並ぶ。表記（秒数を除く）で後ろから照らし合わせる。
fn held_positions<'a>(
    view: &View,
    held: impl DoubleEndedIterator<Item = &'a String>,
) -> Vec<usize> {
    let mut end = view.len();
    let mut positions: Vec<usize> = held
        .rev()
        .map(|text| {
            end = view[..end]
                .iter()
                .rposition(|(t, opacity)| {
                    *opacity == 1.0 && strip_seconds(t) == strip_seconds(text)
                })
                .unwrap_or_else(|| panic!("押下中の項目 {text} が {view:?} に見えていない"));
            end
        })
        .collect();
    positions.reverse();
    positions
}

/// 通常キーを含む項目（秒数を除いた表記）。
fn key_items(view: &View) -> Vec<&str> {
    stripped(view)
        .into_iter()
        .filter(|text| {
            let parsed = parse(text);
            parsed.mouse.is_none() && !parsed.mains.is_empty()
        })
        .collect()
}

fn is_suffix<T: PartialEq>(suffix: &[T], of: &[T]) -> bool {
    suffix.len() <= of.len() && of[of.len() - suffix.len()..] == *suffix
}

/// 同じ値を、まっさらな `Engine`（一時停止したことがない）の設定ウィンドウで書かせた文書。
fn document_of(settings: &Settings) -> String {
    let (mut engine, _) = Engine::new(Loaded::default(), Millis::from_ms(0));
    engine.handle(Event::Ui(UiCommand::OpenSettings), Millis::from_ms(1));
    // 既定値と同じ値は書かない（APR-SC-80）ので、違う値にしてから変える
    let mut other = settings.clone();
    other.appearance.anchor = if settings.appearance.anchor == Anchor::TopLeft {
        Anchor::TopRight
    } else {
        Anchor::TopLeft
    };
    engine.handle(
        Event::Ui(UiCommand::EditSettings(other)),
        Millis::from_ms(2),
    );
    let effects = engine.handle(
        Event::Ui(UiCommand::EditSettings(settings.clone())),
        Millis::from_ms(3),
    );
    let Some(Effect::WriteSettings(document)) = effects.last() else {
        panic!("{effects:?}");
    };
    document.clone()
}

// ---- 性質：Engine ----

proptest! {
    #![proptest_config(config())]

    /// PBT-1：どんな入力列でもパニックせず、表示列は上限以下で、不透明度は 0 より大きく 1 以下、
    /// 表記は KEY-INV-2・KEY-INV-3 の形（修飾キーは決まった順で重複せず、空の項目・重複した通常キーがない）、
    /// 秒数はしきい値以上でキーの項目にだけ添う。
    #[test]
    fn pbt_1_key_inv_1_2_3_15_mou_inv_10_frame_is_well_formed(ops in ops()) {
        run(&ops, |sim, _, outcome| {
            let items = &outcome.after;
            assert!(items.len() <= CAPACITY, "{items:?}");
            for (text, opacity) in items {
                assert!(*opacity > 0.0 && *opacity <= 1.0, "{text}: {opacity}");
                assert!(!text.is_empty());
                let parsed = parse(text);
                let mut sorted = parsed.modifiers.clone();
                sorted.sort();
                sorted.dedup();
                assert_eq!(sorted, parsed.modifiers, "{text}");
                let distinct: BTreeSet<_> = parsed.mains.iter().collect();
                assert_eq!(distinct.len(), parsed.mains.len(), "{text}");
                match parsed.mouse {
                    Some(_) => assert!(parsed.tenths.is_none() && parsed.mains.is_empty(), "{text}"),
                    None => assert!(!(parsed.modifiers.is_empty() && parsed.mains.is_empty()), "{text}"),
                }
                assert!(parsed.tenths.is_none_or(|tenths| tenths >= 10), "{text}");
            }
            assert_eq!(sim.engine.is_paused(), sim.paused);
        });
    }

    /// PBT-2：無視すべき入力（表示停止中・取り直し待ちのキーとボタン、オートリピート、離すまで使わないキー、
    /// 押下を受け取っていないボタンの離し、修飾キーなしの押すのない離す）は見た目を変えず、描き直しも求めない。
    /// 1 つのキー・マウスの入力で項目は高々 1 つ増える。見た目が変わったら描き直しを求める。
    /// キーを離しても（押すのない離すを除く）項目は増えず表記も変わらない（組み合わせ済みから待機に戻っても
    /// 修飾キー単独の項目を出さない。KEY-INV-7）。押すのない離す・ボタン・ホイールで足す項目の表記は、
    /// モデルが追跡している修飾キーとの組み合わせ（`held_modifiers` が追跡している修飾キーをちょうど返し、
    /// マウス操作で変わらない。KEY-INV-9）。表示停止中は何も出さず、表示停止の後の最初のボタンの押下は
    /// ダブルクリックにならない（MOU-INV-6）。
    #[test]
    fn pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should(ops in ops()) {
        run(&ops, |sim, op, outcome| {
            let Outcome { before, after, effects, .. } = outcome;
            if outcome.same_time && before != after {
                assert!(effects.contains(&Effect::Redraw), "{op:?}: 見た目が変わったのに描き直さない");
            }
            if outcome.input && (op.tick_first || matches!(op.step, Step::MouseDown(..) | Step::MouseUp(_) | Step::Wheel(_))) {
                assert!(after.len() <= before.len() + 1, "{op:?}: {before:?} → {after:?}");
            }
            if sim.paused {
                assert!(after.is_empty(), "表示停止中は何も出さない");
                assert_eq!(sim.engine.next_deadline(Millis::from_ms(sim.now)), None);
            }
            match &outcome.expect {
                Expect::Unchanged => {
                    assert_eq!(before, after, "{op:?}");
                    assert!(!effects.contains(&Effect::Redraw), "{op:?}");
                }
                Expect::Kept => {
                    assert_eq!(stripped(before), stripped(after), "{op:?}: 離したら項目か表記が変わった");
                }
                Expect::Tap(text) => {
                    assert_eq!(after.last().map(|(t, _)| t), Some(text), "{op:?}");
                    // 押した時刻に離したものなので、表示時間の後はフェードしている（秒数なし。KEY-INV-21）
                    let later = view(&sim.engine, sim.now + DISPLAY + 1);
                    let (last, opacity) = later.last().unwrap();
                    assert!(last == text && *opacity < 1.0, "{op:?}: {later:?}");
                }
                Expect::Press(texts) => {
                    assert!(after.iter().any(|(t, _)| texts.contains(t)), "{op:?}: {texts:?} が {after:?} にない");
                }
                Expect::Wheel(text) => {
                    assert_eq!(after.last().map(|(t, _)| t), Some(text), "{op:?}");
                }
                _ => {}
            }
        });
    }

    /// PBT-3：押下中の項目は、`Engine` が押下を受け取っていて離していないキー・ボタンだけを含む
    /// （KEY-INV-19、MOU-INV-2）。押下中の修飾キー単独の項目は高々 1 つで最も新しく、押している修飾キーを
    /// すべて含む（KEY-INV-8、KEY-INV-14）。ホイールのラベルは押下中にならない（MOU-R-11）。
    #[test]
    fn pbt_3_key_inv_8_14_19_mou_inv_2_held_items_are_pressed(ops in ops()) {
        run(&ops, |sim, op, outcome| {
            let far = sim.held();
            let tracked_modifiers = modifiers_of(&sim.tracked);
            let mut modifier_only = Vec::new();
            for (index, (text, _)) in far.iter().enumerate() {
                let parsed = parse(text);
                match parsed.mouse {
                    Some(MouseKind::Button(button)) => {
                        assert!(sim.buttons.contains(&button), "{op:?}: {text} が押下中なのに {button:?} を受け取っていない");
                    }
                    Some(MouseKind::Wheel) => panic!("{op:?}: ホイールが押下中 {text}"),
                    None if parsed.mains.is_empty() => modifier_only.push((index, parsed)),
                    None => {
                        for key in &parsed.mains {
                            assert!(sim.tracked.contains(key), "{op:?}: {text} の {key:?} は押されていない（{:?}）", sim.tracked);
                        }
                        for modifier in &parsed.modifiers {
                            assert!(tracked_modifiers.contains(modifier), "{op:?}: {text} の {modifier:?} は押されていない");
                        }
                    }
                }
            }
            assert!(modifier_only.len() <= 1, "{op:?}: {far:?}");
            if let Some((index, parsed)) = modifier_only.first() {
                assert_eq!(*index, far.len() - 1, "{op:?}: 修飾キー単独の項目が最も新しくない {far:?}");
                let newest = outcome.after.last().map(|(text, _)| strip_seconds(text));
                assert_eq!(newest, Some(strip_seconds(&far[*index].0)), "{op:?}");
                let shown: BTreeSet<Modifier> = parsed.modifiers.iter().copied().collect();
                assert!(!tracked_modifiers.is_empty() && tracked_modifiers.is_subset(&shown),
                    "{op:?}: {shown:?} は押している {tracked_modifiers:?} を含まない");
            }
        });
    }

    /// PBT-4：期限（NFR-2、構成 7 節）。Tick の後の期限は今より後か `None`。期限がなければ見た目はこの先も
    /// 変わらず、期限までは表記と項目数が変わらない。離した項目の表記（秒数）は後で変わらない（KEY-INV-15）。
    /// この操作で離した項目（押下中でなくなった項目・押すのない離す・ホイール）は、離してから表示時間（2.0 秒）
    /// の間は不透明度 1、その後のフェード（0.3 秒）の間は 1 から 0 へ時間に比例して下がり、2.3 秒で消える（OV-R-3、
    /// OV-R-4）。最後にすべてを離して時間を進めると、有限回の Tick で全項目が消えて期限がなくなる（MOU-INV-8、OV-R-3）。
    #[test]
    fn pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry(ops in ops()) {
        let mut sim = run(&ops, |sim, op, outcome| {
            let now = sim.now;
            let deadline = sim.engine.next_deadline(Millis::from_ms(now)).map(Millis::as_ms);
            if matches!(op.step, Step::Tick) {
                assert!(deadline.is_none_or(|d| d > now), "{op:?}: Tick の後の期限 {deadline:?} が今 {now} 以前");
            }
            let texts = |v: &View| v.iter().map(|(t, _)| t.clone()).collect::<Vec<_>>();
            match deadline {
                None => assert_eq!(sim.held(), outcome.after, "{op:?}: 期限がないのに見た目が変わる"),
                Some(d) if d > now => {
                    assert_eq!(texts(&view(&sim.engine, d - 1)), texts(&outcome.after), "{op:?}: 期限 {d} の前に表記が変わる");
                }
                Some(_) => {}
            }
            let later = view(&sim.engine, now + op.peek);
            if later.len() == outcome.after.len() {
                for ((text, _), (later_text, opacity)) in outcome.after.iter().zip(&later) {
                    if *opacity < 1.0 {
                        assert_eq!(text, later_text, "{op:?}: 離した項目の表記が変わる");
                    }
                }
            }
            if outcome.same_time {
                assert_fades_from_now(sim, op, outcome);
            }
        });
        sim.drain();
        prop_assert!(sim.view().is_empty(), "{:?}", sim.view());
        prop_assert_eq!(sim.engine.next_deadline(Millis::from_ms(sim.now)), None);
    }

    /// PBT-5：トレイ・設定ウィンドウ・取りこぼし・Windows の設定の操作に返す `Effect` はモデルどおり。
    /// 一時停止はトレイと設定ウィンドウのどちらでも同じ状態を変え（APP-INV-11）、設定ウィンドウは同時に 1 つで
    /// その開閉は一時停止を変えない（APP-INV-5、APP-INV-7）。設定ウィンドウを開いていないと値は変わらず、
    /// 変えた値はすぐ効いて、前と違えば設定値だけの文書を書くよう求める（APR-INV-2、APR-INV-6、APR-INV-7）。
    /// その文書を読むと同じ値になる（ADR-0008）。一時停止の状態（`Engine::is_paused`。トレイの見た目の元）は
    /// どの操作の後もモデルどおりで（APP-INV-4）、モデルでは一時停止中は表示停止（その間の入力を無視することは
    /// PBT-2 で確かめる。APP-INV-3）。書く文書は値だけで決まり（一時停止したことのない `Engine` が同じ値で書く
    /// 文書と同じ）、それを読んで起動し直すと表示中で始まる（APP-INV-15：一時停止の状態は保存しない）。
    #[test]
    fn pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model(ops in ops()) {
        run(&ops, |sim, op, outcome| match &outcome.expect {
            _ if sim.engine.is_paused() != sim.paused => panic!("{op:?}: is_paused が {} でない", sim.paused),
            Expect::Effects(expected) => assert_eq!(&outcome.effects, expected, "{op:?}"),
            Expect::Edit(None) => assert_eq!(outcome.effects, [], "{op:?}"),
            Expect::Edit(Some((settings, save_effects, expected_save))) => {
                let [Effect::Redraw, Effect::WriteSettings(document)] = &outcome.effects[..] else {
                    panic!("{op:?}: {:?}", outcome.effects);
                };
                assert_document_has_only_settings(document);
                let loaded = settings_doc::load(Some(document.as_bytes()));
                assert_eq!(loaded, Loaded { settings: settings.clone(), warnings: vec![] });
                assert_eq!(document, &document_of(settings), "{op:?}: 文書が値以外（一時停止 {}）で変わる", sim.paused);
                let (restarted, effects) = Engine::new(loaded, Millis::from_ms(0));
                assert!(!restarted.is_paused() && effects == [Effect::RequestPressedSnapshot], "{op:?}: {effects:?}");
                assert_eq!(save_effects, expected_save, "{op:?}");
            }
            _ => {}
        });
    }

    /// PBT-11：同時押しのまとめ（KEY-INV-18、KEY-R-21）。新しく押したキーは、そのとき長押し中（秒数を添えた
    /// 押下中）の通常キーを含む項目があるときだけ、最も新しいその項目にまとまる。まとめでは項目数が増えず、
    /// まとめた項目はもとの項目のキーに押したキーを足したもので最も新しく、他の通常キーの項目は変わらない。
    /// 長押し中の項目がなければ、通常キーを含む項目は変わらず（押し出しを除く）、新しい同時押しはできない。
    /// 長押し中に見える項目は、その項目のキーをすべて押し始めてからしきい値（1.0 秒）以上経っている
    /// （起点はキーを押した時刻より前にならないので、しきい値未満の重なりからはまとめない）。
    /// 修飾キー単独の項目が押下中のときは置き換え・更新（KEY-R-8、KEY-R-9）なので対象にしない。
    #[test]
    fn pbt_11_key_inv_18_key_r_21_merge_only_into_long_held_item(ops in ops()) {
        run(&ops, |sim, op, outcome| {
            let Step::Down(key) = op.step else { return };
            if !outcome.fresh_press || !op.tick_first {
                return;
            }
            let Outcome { before, after, held_before, .. } = outcome;
            let positions = held_positions(before, held_before.iter().map(|((text, _), _)| text));
            let mut long = None;
            for (((text, _), since), &at) in held_before.iter().zip(&positions) {
                let parsed = parse(text);
                if parsed.mouse.is_some() {
                    continue;
                }
                if parsed.mains.is_empty() {
                    return; // 修飾キー単独の項目が押下中（KEY-R-8、KEY-R-9）
                }
                if parse(&before[at].0).tenths.is_some() {
                    assert!(since.is_none_or(|since| sim.now - since >= HOLD),
                        "{op:?}: {} はキーを押し始めて {} ms で長押し中", before[at].0, sim.now - since.unwrap());
                    long = Some(at);
                }
            }
            let (key_before, key_after) = (key_items(before), key_items(after));
            let chords = |items: &[&str]| items.iter().filter(|t| parse(t).mains.len() >= 2).count();
            let newest = after.last().map(|(text, _)| parse(text));
            match long {
                None => {
                    assert!(chords(&key_after) <= chords(&key_before), "{op:?}: 長押し中の項目がないのに同時押しができた {before:?} → {after:?}");
                    let kept = match key {
                        Key::Main(_) => {
                            assert_eq!(newest.map(|n| n.mains), Some(vec![key]), "{op:?}: {after:?}");
                            &key_after[..key_after.len() - 1]
                        }
                        Key::Modifier(..) => &key_after[..],
                    };
                    assert!(is_suffix(kept, &key_before), "{op:?}: 長押し中の項目がないのにまとめた {before:?} → {after:?}");
                }
                Some(at) => {
                    assert!(after.len() <= before.len(), "{op:?}: まとめで項目が増えた {before:?} → {after:?}");
                    let target = parse(&before[at].0);
                    let (mut modifiers, mut mains) = (target.modifiers, target.mains);
                    match key {
                        Key::Main(_) => mains.push(key),
                        Key::Modifier(modifier, _) => {
                            modifiers.push(modifier);
                            modifiers.sort();
                            modifiers.dedup();
                        }
                    }
                    let newest = newest.unwrap();
                    assert_eq!((newest.modifiers, newest.mains), (modifiers, mains), "{op:?}: {} にまとまらない {after:?}", before[at].0);
                    let rest: View = before.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, item)| item.clone()).collect();
                    assert_eq!(&key_after[..key_after.len() - 1], &key_items(&rest)[..], "{op:?}: まとめで他の項目が変わった");
                }
            }
        });
    }

    /// PBT-12：残ったキーの項目（KEY-INV-20、KEY-R-22）。時間の経過（Tick）で足される押下中の項目は、
    /// 待ちの起点（キーの離しか修飾キーの押し足しの時刻で、その項目のキーをすべて押し始めた後、かつ通常キーの
    /// 押下・修飾キーを伴うマウス操作・表示停止・取りこぼし・押下の取り直しより後）からしきい値以上経っていて、
    /// 添えた秒数はその起点から数えた値。残ったキーをすべて離した後に足されないことは、押下中の項目が
    /// 押しているキーだけを含むこと（PBT-3）で確かめる。
    #[test]
    fn pbt_12_key_inv_20_key_r_22_leftover_counts_from_since(ops in ops()) {
        run(&ops, |_, op, outcome| {
            for tick in &outcome.ticks {
                let Some(text) = &tick.added else { continue };
                let tenths = parse(text).tenths.unwrap_or_else(|| panic!("{op:?}: 残ったキーの項目 {text} に秒数がない"));
                let from = tick.pressed_since.unwrap_or(0);
                assert!(
                    tick.starts.iter().any(|&since| since >= from && tick.at - since >= HOLD && (tick.at - since) / 100 == tenths),
                    "{op:?}: {} の {text} は、起点になりうる時刻 {:?}（キーを押し始めた {from} 以降）のどれから数えても合わない",
                    tick.at, tick.starts,
                );
            }
        });
    }
}

/// この操作で離した項目の不透明度は、今から表示時間の間は 1、フェードの間は比例して下がり、その後は消える
/// （OV-R-3、OV-R-4）。離すだけの操作（キーの離し・ボタンの離し・押下の一覧）では押下中でなくなった項目を、
/// 押すのない離す・ホイールでは足した項目を見る。他の操作は項目を消しうる（置き換え・まとめ・押し出し）ので、
/// 押下中でなくなった項目が離したものか消したものか見分けられず、対象にしない。同じ表記の項目は新しいほど
/// 後ろにあり後で消えるので、最も新しいものを見る。
fn assert_fades_from_now(sim: &Sim, op: &Op, outcome: &Outcome) {
    let held_after = sim.held();
    let still_held = stripped(&held_after);
    let mut released: Vec<String> = Vec::new();
    match (&outcome.expect, &op.step) {
        (Expect::Tap(text) | Expect::Wheel(text), _) => released.push(text.clone()),
        (Expect::Kept, _) | (_, Step::MouseUp(_) | Step::Snapshot { .. }) => {
            let mut remaining = still_held.clone();
            for ((text, _), _) in &outcome.held_before {
                let base = strip_seconds(text);
                match remaining.iter().position(|t| *t == base) {
                    Some(at) => {
                        remaining.remove(at);
                    }
                    None => released.push(base.to_string()),
                }
            }
        }
        _ => {}
    }
    for text in released
        .iter()
        .filter(|t| !still_held.contains(&t.as_str()))
    {
        for d in [
            0,
            1,
            DISPLAY - 1,
            DISPLAY,
            DISPLAY + 1,
            DISPLAY + FADE / 2,
            DISPLAY + FADE - 1,
            DISPLAY + FADE,
            op.peek,
        ] {
            let later = view(&sim.engine, sim.now + d);
            let found = later.iter().rev().find(|(t, _)| strip_seconds(t) == text);
            match found {
                _ if d >= DISPLAY + FADE => assert!(
                    found.is_none(),
                    "{op:?}: 離して {d} ms の {text} が消えていない {later:?}"
                ),
                None => panic!("{op:?}: 離して {d} ms の {text} がない {later:?}"),
                Some((_, opacity)) => {
                    let expected = if d <= DISPLAY {
                        1.0
                    } else {
                        1.0 - (d - DISPLAY) as f32 / FADE as f32
                    };
                    assert!(
                        (opacity - expected).abs() < 1e-4,
                        "{op:?}: 離して {d} ms の {text} の不透明度 {opacity}（{expected} のはず）"
                    );
                }
            }
        }
    }
}

/// 設定ファイルの文書は `[appearance]` と 3 項目だけ（APR-INV-7、ADR-0008）。
fn assert_document_has_only_settings(document: &str) {
    let lines: Vec<&str> = document.split("\r\n").collect();
    assert_eq!(lines.len(), 5, "{document:?}");
    assert_eq!(lines[0], "[appearance]");
    for (line, name) in lines[1..4].iter().zip(["monitor", "anchor", "text_size"]) {
        assert!(line.starts_with(&format!("{name} = ")), "{document:?}");
    }
    assert_eq!(lines[4], "");
}

// ---- 性質：設定の文書 ----

/// 任意のモニタの指定。識別子は `MonitorId::new` が作れるものだけ（「primary」は作れず、「Primary」は作れる）。
fn any_monitor() -> impl Strategy<Value = MonitorRef> {
    let id = prop_oneof![
        any::<String>(),
        select(vec!["primary".to_string(), "Primary".to_string()]),
    ];
    prop_oneof![
        Just(MonitorRef::Primary),
        id.prop_filter_map("1 行の値にならない識別子", |id| {
            MonitorId::new(&id).map(MonitorRef::Monitor)
        }),
    ]
}

fn any_settings() -> impl Strategy<Value = Settings> {
    (
        any_monitor(),
        select(ANCHORS.to_vec()),
        TextSize::MIN..=TextSize::MAX,
    )
        .prop_map(|(monitor, anchor, size)| Settings {
            appearance: AppearanceSettings {
                monitor,
                anchor,
                text_size: TextSize::new(size).unwrap(),
            },
        })
}

/// 設定ファイルの 1 行。`true` は 4 種類（空行・注釈・節・項目）のどれでもない行。
fn ini_line() -> impl Strategy<Value = (String, bool)> {
    let name = select(vec![
        "monitor",
        "anchor",
        "text_size",
        "other",
        " anchor ",
        "Anchor",
    ]);
    let value = prop_oneof![
        select(vec![
            "",
            "primary",
            "top-left",
            "top-right",
            "bottom-left",
            "bottom-right",
            "-1",
            "0",
            "7",
            "8",
            "24",
            "96",
            "97",
            "4294967296",
            "+24",
            " 24 ",
            "２４",
            "a = b",
            "; x",
        ])
        .prop_map(String::from),
        "[^\r\n]{0,12}",
    ];
    prop_oneof![
        Just((String::new(), false)),
        select(vec!["; 注釈", "# 注釈", "  ;x"]).prop_map(|s| (s.to_string(), false)),
        select(vec!["[appearance]", "[ appearance ]", "[other]", "[]"])
            .prop_map(|s| (s.to_string(), false)),
        (name, value).prop_map(|(n, v)| (format!("{n}={v}"), false)),
        select(vec!["garbage", "[appearance", "monitor"]).prop_map(|s| (s.to_string(), true)),
    ]
}

proptest! {
    #![proptest_config(config())]

    /// PBT-6：書いた文書を読むと同じ値になる（ADR-0008、APR-R-26）。表示先・隅・文字サイズのどの組み合わせでも。
    #[test]
    fn pbt_6_adr_0008_apr_r_26_written_document_reads_back(settings in any_settings()) {
        let document = document_of(&settings);
        assert_document_has_only_settings(&document);
        prop_assert_eq!(settings_doc::load(Some(document.as_bytes())), Loaded { settings, warnings: vec![] });
    }

    /// PBT-7：任意のバイト列を読んでもパニックせず、値は範囲内でそろっている（APR-INV-1、APR-INV-2）。
    /// 壊れていたら全項目が既定値（APR-R-23）、値の誤りはその項目だけ既定値（APR-R-24）。
    #[test]
    fn pbt_7_apr_inv_1_2_apr_r_23_24_any_bytes_load_to_valid_settings(bytes in vec(any::<u8>(), 0..256)) {
        assert_loaded_is_valid(&settings_doc::load(Some(&bytes)));
    }

    /// PBT-8：設定ファイルらしい行の列でも同じ。4 種類のどれでもない行があるときだけ壊れている（APR-R-23）。
    #[test]
    fn pbt_8_apr_r_23_24_ini_like_documents(
        lines in vec(ini_line(), 0..12),
        crlf in any::<bool>(),
        bom in any::<bool>(),
    ) {
        let text = lines.iter().map(|(line, _)| line.as_str()).collect::<Vec<_>>().join(if crlf { "\r\n" } else { "\n" });
        let text = if bom { format!("\u{feff}{text}") } else { text };
        let loaded = settings_doc::load(Some(text.as_bytes()));
        assert_loaded_is_valid(&loaded);
        let broken = lines.iter().any(|(_, broken)| *broken);
        prop_assert_eq!(loaded.warnings.contains(&Warning::Broken), broken, "{:?}", text);
    }

    /// PBT-9：文字サイズの数値欄はどんな入力でも範囲内になり、整数は端で止め、整数でなければ直前の値（APR-R-1、APR-R-2、APR-INV-1）。
    #[test]
    fn pbt_9_apr_r_1_2_apr_inv_1_text_size_input_stays_in_range(
        text in prop_oneof!["[ 0-9+-]{0,24}", any::<String>()],
        previous in TextSize::MIN..=TextSize::MAX,
    ) {
        let previous = TextSize::new(previous).unwrap();
        let size = TextSize::from_input(&text, previous).pt();
        prop_assert!((TextSize::MIN..=TextSize::MAX).contains(&size));
        match text.trim().parse::<i128>() {
            Ok(pt) => prop_assert_eq!(i128::from(size), pt.clamp(i128::from(TextSize::MIN), i128::from(TextSize::MAX))),
            Err(_) => prop_assert_eq!(size, previous.pt()),
        }
    }
}

fn assert_loaded_is_valid(loaded: &Loaded) {
    let appearance = &loaded.settings.appearance;
    let defaults = AppearanceSettings::default();
    assert!((TextSize::MIN..=TextSize::MAX).contains(&appearance.text_size.pt()));
    if let MonitorRef::Monitor(id) = &appearance.monitor {
        assert_eq!(MonitorId::new(id.as_str()).as_ref(), Some(id));
    }
    if loaded.warnings.contains(&Warning::Broken) {
        assert_eq!(
            loaded,
            &Loaded {
                settings: Settings::default(),
                warnings: vec![Warning::Broken]
            }
        );
    }
    for warning in &loaded.warnings {
        match warning {
            Warning::Broken => {}
            Warning::Invalid(Field::Monitor) => assert_eq!(appearance.monitor, defaults.monitor),
            Warning::Invalid(Field::Anchor) => assert_eq!(appearance.anchor, defaults.anchor),
            Warning::Invalid(Field::TextSize) => {
                assert_eq!(appearance.text_size, defaults.text_size)
            }
        }
    }
}

// ---- 性質：配置 ----

fn any_monitor_at(id: &'static str) -> impl Strategy<Value = Monitor> {
    (
        -10_000..10_000i32,
        -10_000..10_000i32,
        0..8000u32,
        0..8000u32,
        96..=480u32,
    )
        .prop_map(move |(x, y, width, height, dpi)| Monitor {
            id: monitor_id(id),
            work_area: jockey_app::Rect {
                x,
                y,
                size: Size { width, height },
            },
            dpi: NonZeroU32::new(dpi).unwrap(),
        })
}

fn text_sizes() -> impl Strategy<Value = Vec<Size>> {
    vec(
        (0..3000u32, 0..3000u32).prop_map(|(width, height)| Size { width, height }),
        0..=CAPACITY,
    )
}

proptest! {
    #![proptest_config(config())]

    /// PBT-10：配置（APR-INV-3、APR-R-35、APR-INV-13 の縦）。最も新しい項目は必ず描き、描く項目は古い側を
    /// 飛ばした連続した並びで、1 行に 1 項目を古い順に上から重ならずに積み、基準の隅の側に揃い、文字は項目の
    /// 範囲の中。窓は、最も新しい項目だけで作業領域より大きい場合を除き、作業領域の中に収まる。
    #[test]
    fn pbt_10_apr_inv_3_13_apr_r_35_placement_stays_in_work_area(
        primary in any_monitor_at("1"),
        other in any_monitor_at("2"),
        target in select(vec!["primary", "1", "2", "missing"]),
        anchor in select(ANCHORS.to_vec()),
        size in TextSize::MIN..=TextSize::MAX,
        sizes in text_sizes(),
    ) {
        let monitor = match target {
            "primary" => MonitorRef::Primary,
            id => MonitorRef::Monitor(monitor_id(id)),
        };
        let settings = Settings { appearance: AppearanceSettings { monitor: monitor.clone(), anchor, text_size: TextSize::new(size).unwrap() } };
        let layout = MonitorLayout::new(primary, vec![other]);
        let (engine, _) = Engine::new(Loaded { settings, warnings: vec![] }, Millis::from_ms(0));
        let frame = engine.frame(Millis::from_ms(0));
        let placed = frame.screen(&layout).place(&sizes);
        let area = layout.target(&monitor).monitor.work_area;
        let window = placed.window;
        let Some(newest) = placed.items.last() else {
            prop_assert!(sizes.is_empty());
            return Ok(());
        };
        prop_assert_eq!(newest.index, sizes.len() - 1);
        let skipped = placed.items[0].index;
        for (drawn, item) in placed.items.iter().enumerate() {
            prop_assert_eq!(item.index, skipped + drawn);
            prop_assert_eq!(item.text.size, sizes[item.index]);
            let (a, t) = (item.area, item.text);
            prop_assert!(a.x >= 0 && a.y >= 0 && a.right() <= window.size.width as i32 && a.bottom() <= window.size.height as i32, "{:?}", placed);
            prop_assert!(t.x >= a.x && t.y >= a.y && t.right() <= a.right() && t.bottom() <= a.bottom(), "{:?}", placed);
            let aligned = match anchor {
                Anchor::TopLeft | Anchor::BottomLeft => a.x == 0,
                Anchor::TopRight | Anchor::BottomRight => a.right() == window.size.width as i32,
            };
            prop_assert!(aligned, "{:?}", placed);
        }
        for pair in placed.items.windows(2) {
            prop_assert!(pair[1].area.y >= pair[0].area.bottom(), "{:?}", placed);
        }
        // 向きごとに：収まるなら作業領域の中、最も新しい項目だけで作業領域より大きいなら、その 1 項目だけを
        // 描いて左端・上端を作業領域に揃える（APR-R-35 の例外）
        let wide = newest.area.size.width > area.size.width;
        let tall = newest.area.size.height > area.size.height;
        if wide || tall {
            prop_assert_eq!(placed.items.len(), 1, "{:?}", placed);
        }
        let x_ok = if wide { window.x == area.x } else { window.x >= area.x && window.right() <= area.right() };
        let y_ok = if tall { window.y == area.y } else { window.y >= area.y && window.bottom() <= area.bottom() };
        prop_assert!(x_ok && y_ok, "窓 {:?} が作業領域 {:?} からはみ出す：{:?}", window, area, placed);
    }
}

// ---- 反例から作った例 ----

/// PBT-3 の反例（KEY-R-22、KEY-INV-19）：Ctrl+Tab（Tab の押すは Windows が取る）の後の残った Ctrl の待ちの間に、
/// 長押し中の「a」へ Shift をまとめて「A」にした。Shift はまとめた項目に見えているので残ったキーの項目
/// 「Ctrl + Shift」は出さず、Shift を離せば「A」は押下中でなくなる。
#[test]
fn key_r_22_key_inv_19_modifier_merged_during_leftover_wait_cancels_it() {
    let (ctrl, shift) = (
        Key::Modifier(Modifier::Ctrl, Side::Left),
        Key::Modifier(Modifier::Shift, Side::Left),
    );
    let (a, tab) = (
        main_key(MainKey::character('A')),
        main_key(MainKey::Named(NamedKey::Tab)),
    );
    let (mut engine, _) = Engine::new(Loaded::default(), Millis::from_ms(0));
    let mut send = |event: Event, at: u64| {
        engine.handle(event, Millis::from_ms(at));
    };
    send(
        Event::Pressed {
            keys: [].into_iter().collect(),
            buttons: PressedButtons::default(),
        },
        0,
    );
    send(Event::Key(KeyEvent::down(a, Some('a'), Some('A'))), 0);
    send(Event::Key(KeyEvent::down(ctrl, None, None)), 1);
    send(Event::Key(KeyEvent::up(tab)), 2);
    send(Event::Key(KeyEvent::down(shift, None, None)), 1000);
    send(Event::Tick, 2000);
    let texts = |engine: &Engine, at: u64| {
        view(engine, at)
            .into_iter()
            .map(|(t, _)| t)
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(&engine, 2000), ["Ctrl + Tab", "A 1.0秒"]);
    engine.handle(Event::Key(KeyEvent::up(shift)), Millis::from_ms(2001));
    assert!(
        !texts(&engine, 2001 + FAR)
            .iter()
            .any(|t| t.starts_with("A ")),
        "Shift を離した後も「A」が押下中"
    );
}
