//! The option pages (P118): Settings' six tabs, the Garage's three, the game modifiers and the
//! mods, each a list of [`Row`]s that change in place. A row knows its name, its value, every choice
//! it has, what it does and, dimmed, why it does not apply — the side panel draws all of it.

use super::*;
use game_sim::modifiers::Category;

#[path = "menu_physics.rs"]
pub mod physics;

/// Settings' tabs, which L1 and R1 step through, round from either end.
/// Display is the screen's HUD and its aspect ratio (P176); Graphics (P128) the world's draw, the picture and its rate, under
/// headings, with the Original Game page's graphics sub-switches (P126). The Original Game page is
/// the Ride tab's, a row there opening it (P179), and no tab of its own.
pub const SETTINGS_TABS: [&str; 6] = ["Pilotagem", "Tela", "Gráficos", "Áudio", "Controles", "Câmera"];
pub const TAB_RIDE: usize = 0;
/// The Tricks row's help (MD16): what MX vs. ATV's tricks add, and what is the port's own.
const TRICKS_HELP: &str = "Original são as manobras do MX Unleashed. Pacotes de Manobras adiciona os pacotes ligados abaixo, da pasta de mods: \
     manobras extras no Xis e no Quadrado (os botões livres do esquema da moto), sozinhos, juntos e com Círculo, Triângulo e R1, \
     e, segurando o R1, um toque para o lado ao sair da rampa \
     para um 360 e um para frente para um mortal para frente. O mortal para frente é próprio desta versão, não está em nenhum dos jogos, e mostra a pose do \
     mortal para trás. Online é sempre Original.";
/// The Garage's Handling row's help (MD40, P315d).
const HANDLING_HELP: &str = "Como a moto deste jogador se comporta. Original são as motos do MX Unleashed. MX vs. ATV usa os arquivos de moto daquele jogo, \
     de um pacote de manobras na pasta de mods, e o mortal para trás dele, que só arma segurando o R1 ao puxar para trás na rampa. Untamed usa os mesmos \
     arquivos com as etapas que o MX vs. ATV Untamed refez, até onde foram portadas. Num lobby que você hospeda, vale a do 1P \
     (a do Untamed como a do MX vs. ATV), e só jogadores com o mesmo pacote de manobras podem entrar.";
/// The Brake Gyro row's help (P226).
const BRAKE_GYRO_HELP: &str = "Opção do MX vs. ATV: segurar o freio no ar gira a moto com a frente para cima. Ligado é o padrão daquele jogo. \
     Online e no lobby as motos mantêm o padrão.";
/// The Gas Gyro row's help (P226).
const GAS_GYRO_HELP: &str = "Opção do MX vs. ATV: segurar o acelerador no ar gira a moto com a frente para baixo, quando o Giro no Freio não está \
     girando ela. Desligado é o padrão daquele jogo. Online e no lobby as motos mantêm o padrão.";
/// The Air Wrecks row's help (P138). The nose-down landing is S325's: off, a bike nosed past straight
/// down reads its pitch folded back under the ground's limit, so it touches down on its front wheel
/// and rides on where the original throws the rider in the air.
const AIR_WRECKS_HELP: &str = "Se o ângulo da moto no ar derruba o piloto: de cabeça para baixo, com a frente demais para baixo ou rolada demais. \
     Desligado, você completa todo salto e só o pouso é julgado: desça de cabeça para baixo, ou com a frente além da vertical, e o \
     piloto cai ao tocar o chão, onde o jogo original derruba antes. Ligado é o jogo original.";
/// The Backwards Landings Bail row's help (S161).
const BACKWARDS_BAIL_HELP: &str = "Se pousar com a moto virada contra o sentido do movimento derruba o piloto. \
     O jogo original julga o pouso atravessado por um ângulo que lê um pouco além de 135 graus como quase reto, então a moto \
     segue e gira de volta. Desligado é o jogo original.";
/// The Props Put Back row's help (S475).
const PROPS_PUT_BACK_HELP: &str = "Se os objetos derrubados voltam ao lugar quando você respawna ou cruza a linha de largada numa corrida. \
     O jogo original deixa eles onde caíram até cada um voltar sozinho. Desligado é o jogo original. Não vale online.";
pub const TAB_DISPLAY: usize = 1;
pub const TAB_GRAPHICS: usize = 2;
pub const TAB_AUDIO: usize = 3;
pub const TAB_CONTROLS: usize = 4;
pub const TAB_CAMERA: usize = 5;
/// The Garage's tabs, each starting with the same Player row.
pub const GARAGE_TABS: [&str; 3] = ["Piloto", "Máquinas", "Equipamento"];
/// The Garage's machine picker (P315c): the bike's class, model and paint and every flier kind on
/// one tab, MX Unleashed's beside each installed machine pack's. Its stage shows the bike, or the
/// flier whose row is under the cursor (P315a).
pub const TAB_MACHINES: usize = 1;
/// The tabs the machine picker took the place of (P315c), still words `--screen` takes for it.
const MACHINES_WAS: [&str; 2] = ["bike", "fliers"];

/// The players a Player row steps through: the concept's 1P to 4P.
pub const PLAYERS: usize = 4;

/// The six sliders in the concept's order, by their index in [`Mix::levels`].
const LEVELS: [(usize, &str, &str); 6] = [
    (0, "Música", "A trilha sonora do disco."),
    (2, "Efeitos sonoros", "Pousos, batidas, o mundo."),
    (4, "Motor", "Sua moto e a de todo mundo."),
    (3, "Torcida", "As arquibancadas das pistas que têm."),
    (5, "Efeitos do menu", "Cliques e sons nestes menus."),
    (1, "Trilhas do usuário", "Músicas da pasta de músicas ao lado do disco e dos pacotes de música dos mods."),
];

/// The camera sliders' names and what they do, in [`CameraView::get`]'s order.
const CAMERAS: [(&str, &str); 5] = [
    ("Campo de visão", "A largura da visão: o ângulo original, aberto ou fechado por estes graus."),
    ("Distância da moto", "Quão atrás da moto fica a câmera que acompanha."),
    ("Altura da moto", "Quão acima da moto ela fica."),
    ("Distância do biplano", "Quão atrás do biplano."),
    ("Altura do biplano", "Quão acima do biplano."),
];

/// One preset's sliders (P163), in [`cameras::Look::get`]'s order.
const PRESET_CAMERAS: [(&str, &str); cameras::SLIDERS] = [
    ("Campo de visão", "A largura da visão desta predefinição: o ângulo original, aberto ou fechado por estes graus."),
    ("Distância", "Quão atrás da máquina esta predefinição fica."),
    ("Altura", "Quão acima da máquina esta predefinição fica."),
    ("Ângulo", "O quanto esta predefinição olha de cima para a máquina: o olho sobe ou desce estes graus, mantendo a distância."),
    ("Atraso da mira", "O quão devagar a mira desta predefinição acompanha a máquina: menor mantém cravada, maior deixa atrasar."),
    ("Atraso de acompanhamento", "O quão devagar o olho desta predefinição acompanha a máquina: menor mantém colado, maior deixa abrir e alcançar depois."),
];

/// The first-person camera's sliders (P389), in [`FpTrim::get`]'s order.
const FIRST_PERSON: [(&str, &str); FP_SLIDERS] = [
    ("Balanço da cabeça", "Quanto do balanço da cabeça do piloto o olho em primeira pessoa mantém: tudo, como o original; nada mantém parado na moto."),
    ("Olho para cima", "O olho em primeira pessoa movido para cima ou para baixo, em pés ao longo da moto."),
    ("Olho para frente", "O olho em primeira pessoa movido para frente ou para trás, em pés ao longo da moto."),
    ("Campo de visão em 1ª pessoa", "A largura da visão em primeira pessoa: o ângulo original, aberto ou fechado por estes graus."),
];

/// What Music Plays offers, as `settings.txt`'s words; One Song is a song's id there.
const PLAYS: [&str; 4] = ["Aleatório", "Em ordem", "Uma música", "Desligado"];
const PLAYS_ONE: usize = 2;

/// The game a song's id is from (P317), as [`super::MusicGame`]'s key and whether it is a pack's:
/// `mod:<pack>/<file>` a music pack's, any other the source's its prefix names.
fn song_game(id: &str) -> (&str, bool) {
    match id.strip_prefix("mod:") {
        Some(rest) => (rest.split('/').next().unwrap_or_default(), true),
        None => (id.split(':').next().unwrap_or_default(), false),
    }
}

/// What a row is, which is how it changes and how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One of a few choices, left and right stepping them and Cross the next.
    Choice,
    /// A number with a meter: left and right step it.
    Slider,
    /// Cross does it.
    Action,
    /// Cross opens another page.
    Opens,
    /// A heading between rows, which the cursor steps over.
    Heading,
    /// Whose the rows under it are.
    Player,
    /// A machine's tile in the Garage's grid (P341): laid out in lines, left and right between
    /// them, L1 and R1 its livery.
    Tile,
}

/// Which setting a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Player,
    Wrecks,
    AirWrecks,
    BackwardsBail,
    /// Props Put Back (S475): knocked props back on a poof or at the start line.
    PropsPutBack,
    /// Whether a wreck rumbles the pad (P183), every player's.
    Vibration,
    Bays,
    Modifiers,
    Hud,
    Speedometer,
    Minimap,
    HudScale,
    DrawDistance,
    WorldSky,
    TextureFiltering,
    /// What casts the sun's shadows (V108, user 2026-10-30): Off, On or All.
    Shadows,
    /// How they are drawn: the Shadows departure's row (the original's), with Low a third choice.
    ShadowQuality,
    /// The Ride tab's Updates (P191), on the desktop alone.
    Updates,
    /// The Display tab's Aspect Ratio (P176): the Picture departure's row, as Draw Distance is the fog's.
    AspectRatio,
    /// The Display tab's Button Icons (P281): Auto, or one style for every controller.
    ButtonIcons,
    RenderScale,
    VSync,
    FrameLimit,
    /// The Graphics tab's Show FPS (2026-10-29): the ride's frame rate in the top right.
    ShowFps,
    /// The Graphics tab's 16-Bit Colour (F114): the original's dithered 16-bit frame.
    Colour16,
    /// The Display tab's Auto Photos switches (P390), by their place in [`super::AutoPhotos::WORDS`].
    AutoPhoto(usize),
    /// The Graphics tab's Preset row (P223): Auto, a preset, or Custom.
    VideoPreset,

    /// Model Detail (P223).
    Detail,
    Mix,
    /// A slider by its index in [`Mix::levels`].
    Level(usize),
    MusicPlays,
    /// One game the songs come from (P317), by its place in [`Menu::music_games`]: on or off.
    MusicGame(usize),
    Song,
    SkipSong,
    /// Back to the song before, and the music held or played on (P174): the pause player's two.
    BackSong,
    HoldMusic,
    /// A seat's one Controls choice (P81): New, or Original on one of its controller presets.
    BikeLayout,
    /// The new layout's keyboard (P207): modern MX games' or P80's home row, the host's.
    Keyboard,
    PlaneLayout,
    /// A seat's session markers (P129), on or off.
    Markers,
    /// A seat's pad axis for Untamed's analogue preload (P367), one of [`PreloadAxis::ALL`].
    PreloadAxis,
    /// A seat's sticks (P386): single, the original's, or dual — the right stick leans.
    Sticks,
    /// The Controls tab's experimental stick dead zone (I8): off — the original's — or one of
    /// [`game_sim::modifiers::DEAD_ZONES`], held as a seat's [`Knob::StickDeadZone`].
    DeadZone,
    Nintendo,
    Controller,
    Pressure,
    /// A camera slider by its index in [`CAMERAS`].
    Camera(usize),
    CameraDefault,
    CameraOriginal,
    /// Which preset the camera sliders move (P163): every preset, one of the disc's, or one of the
    /// player's own.
    CameraPreset,
    /// One preset's slider, by its index in [`PRESET_CAMERAS`].
    CameraOwn(usize),
    /// A disc preset back on every preset's numbers.
    CameraFollow,
    CameraSave,
    /// One of the player's own presets framed over by what Save as New Preset copies (P229).
    CameraSaveOver,
    CameraDelete,
    /// What the camera button cycles through.
    CameraCycle,
    /// A first-person camera slider (P389), by its index in [`FIRST_PERSON`].
    FirstPerson(usize),
    Garage(roster::Row),
    Knob(Knob),
    /// The modifiers page's Machine row (P272): whose knobs show under it.
    ModsMachine,
    LoadPreset,
    SavePreset,
    /// The preset Load Preset is on, kept over with the set now (P229).
    SaveOverPreset,
    DeletePreset,
    ResetMods,
    ModsFolder,
    /// Browse the Store (P198).
    Store,
    /// Upload to the Store (P199): the store screen's Upload page.
    Upload,
    /// A mod pack by its place in [`Menu::packs`].
    Pack(usize),
    /// A music pack by its place in [`Menu::music_packs`] (P122).
    MusicPack(usize),
    Tricks,
    /// A trick pack's switch by its place in [`Menu::trick_packs`] (MD77).
    TrickPack(usize),
    /// How a seat's bike handles (MD40): the Garage's Bike tab row since P315d.
    Handling,
    /// MX vs. ATV's Brake Gyro and Gas Gyro options (P226).
    BrakeGyro,
    GasGyro,
    /// A machine's tile on the Garage's grid (P341), by its place in [`Menu::garage_tiles`] or
    /// [`Menu::pause_tiles`].
    Tile(usize),
    /// The Original switch (P126), and each departure's under it.
    Original,
    /// The Ride tab's row into the Original Game page (P179).
    OriginalPage,
    Departure(Departure),
    /// P387: the Ride tab's physics editor switch and its row into the page; the page's knobs by
    /// their place in [`physics::Panel::knobs`], and its Save, Load and Reset.
    PhysicsEditor,
    PhysicsPage,
    PhyKnob(usize),
    PhySave,
    PhyLoad,
    PhyReset,
    Heading,
}

/// One row of an option page as drawn and changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub key: Key,
    pub kind: Kind,
    pub label: String,
    pub value: String,
    /// Every choice, and the one it is on: the side panel lists them.
    pub choices: Vec<String>,
    pub now: Option<usize>,
    /// A line under each choice in the side panel, where the concept has one.
    pub tips: Vec<String>,
    /// A heading line over each choice in the open dropdown, where one is not empty (P317a: the Song
    /// list's games); the cursor and a click step over it.
    pub heads: Vec<String>,
    /// What the row does.
    pub about: String,
    /// Why the row does not apply, which dims it and keeps it as it is.
    pub off: Option<String>,
    /// A slider's fill, 0 to 1.
    pub meter: Option<f32>,
    /// A modifier that is the world's, one value for every player.
    pub world: bool,
    /// A last line for the side panel.
    pub note: Option<String>,
}

impl Row {
    pub(super) fn new(key: Key, kind: Kind, label: &str, about: &str) -> Row {
        Row {
            key,
            kind,
            label: label.into(),
            value: String::new(),
            choices: Vec::new(),
            now: None,
            tips: Vec::new(),
            heads: Vec::new(),
            about: about.into(),
            off: None,
            meter: None,
            world: false,
            note: None,
        }
    }

    fn choice(key: Key, label: &str, choices: &[&str], now: usize, about: &str) -> Row {
        let mut r = Row::new(key, Kind::Choice, label, about);
        r.choices = choices.iter().map(|c| c.to_string()).collect();
        r.now = Some(now.min(choices.len().saturating_sub(1)));
        r.value = r.choices.get(now).cloned().unwrap_or_default();
        r
    }

    fn on_off(key: Key, label: &str, on: bool, about: &str) -> Row {
        Row::choice(key, label, &["Ligado", "Desligado"], usize::from(!on), about)
    }

    fn slider(key: Key, label: &str, value: String, meter: f32, about: &str) -> Row {
        let mut r = Row::new(key, Kind::Slider, label, about);
        r.value = value;
        r.meter = Some(meter.clamp(0.0, 1.0));
        r
    }

    fn action(key: Key, label: &str, about: &str) -> Row {
        Row::new(key, Kind::Action, label, about)
    }

    pub(super) fn heading(label: &str) -> Row {
        Row::new(Key::Heading, Kind::Heading, label, "")
    }

    pub(super) fn off_if(mut self, off: bool, why: &str) -> Row {
        if off {
            self.off = Some(why.into());
        }
        self
    }

    fn tips(mut self, tips: &[&str]) -> Row {
        self.tips = tips.iter().map(|t| t.to_string()).collect();
        self
    }

    /// Whether the cursor can stop on it.
    pub fn selectable(&self) -> bool {
        self.kind != Kind::Heading
    }

    /// Whether the row is a dropdown (P277, opentennis's B498): a choice of [`LIST`] or more. A row
    /// that picks something for a press to do (Load Preset, Save Over) keeps its left and right.
    pub fn many(&self) -> bool {
        self.kind == Kind::Choice && self.choices.len() >= LIST && !matches!(self.key, Key::LoadPreset | Key::CameraSaveOver | Key::Garage(_) | Key::Handling)
    }

    /// Whether Cross opens the row's dropdown now: a [`Row::many`] row that is not dimmed.
    pub fn listed(&self) -> bool {
        self.many() && self.off.is_none()
    }
}

/// The Stick Dead Zone row's choices (I8): off, then [`game_sim::modifiers::DEAD_ZONES`] narrowing.
fn dead_zone_ring() -> Vec<u16> {
    std::iter::once(game_sim::modifiers::ORIGINAL).chain(game_sim::modifiers::DEAD_ZONES).collect()
}

/// P277: rows with this many choices or more open a dropdown list on Cross; an On/Off row and every
/// other two-way row keeps flipping on it.
pub const LIST: usize = 3;

/// P277: a dropdown choice's short hint, beside it in the list and the side panel, where the row's
/// own has none.
fn hint(key: Key, choice: &str) -> &'static str {
    match (key, choice) {
        (Key::DeadZone, "Desligado") => "o 0,30 original",
        (Key::DeadZone, "0.00") => "nenhuma: qualquer movimento conta",
        (Key::DeadZone, _) => "experimental: zona menor",
        (Key::Updates, "Perguntar") => "Quadrado atualiza",
        (Key::Updates, "Sempre") => "atualiza sozinho",
        (Key::Updates, "Nunca") => "nunca consulta o GitHub",
        (Key::AspectRatio, "Automático") => "preenche a janela",
        (Key::AspectRatio, "4:3") => "a TV do original",
        (Key::AspectRatio, "16:9") => "tela larga",
        (Key::AspectRatio, "16:10") => "formato de notebook",
        (Key::AspectRatio, "21:9") => "ultralarga",
        (Key::AspectRatio, "Esticar") => "preenche, como o Automático",
        (Key::ButtonIcons, "Automático") => "o de cada controle",
        (Key::ButtonIcons, "PlayStation") => "Xis, Círculo, Quadrado, Triângulo",
        (Key::ButtonIcons, "Xbox") => "A, B, X, Y",
        (Key::ButtonIcons, "Switch") => "B, A, Y, X da Nintendo",
        (Key::ButtonIcons, "Genérico") => "onde cada botão fica",
        (Key::VideoPreset, "Automático") => "escolhe e ajusta sozinho",
        (Key::VideoPreset, "Alto") => "todas as sombras, névoa longe",
        (Key::VideoPreset, "Médio") => "Alto com otimizações",
        (Key::VideoPreset, "Baixo") => "menos detalhe, mais fps",
        (Key::VideoPreset, "Steam Deck") => "para a tela do Deck",
        (Key::VideoPreset, "Celular") => "para celulares e tablets",
        (Key::VideoPreset, "Personalizado") => "sua própria mistura",
        (Key::DrawDistance, "Mapa inteiro") => "tudo, com uma névoa leve",
        (Key::DrawDistance, "8x") => "oito vezes mais longe",
        (Key::DrawDistance, "4x") => "quatro vezes mais longe",
        (Key::DrawDistance, "Original") => "a névoa do jogo",
        (Key::TextureFiltering, "16x") => "mais nítida de longe",
        (Key::TextureFiltering, "8x" | "4x") => "nítida, um pouco mais rápida",
        (Key::TextureFiltering, "2x") => "mais suave de longe",
        (Key::TextureFiltering, "Desligado") => "o borrão do original",
        (Key::Shadows, "Desligado") => "só a do chão",
        (Key::Shadows, "Ligado") => "motos, pilotos, máquinas",
        (Key::Shadows, "Todos") => "o mundo inteiro também",
        (Key::ShadowQuality, "Original") => "a mancha suave do jogo",
        (Key::ShadowQuality, "Baixa") => "projetadas em tudo",
        (Key::ShadowQuality, "Alta") => "mais nítidas de perto",
        (Key::RenderScale, "Automático") => "cai quando o fps aperta",
        (Key::RenderScale, "100%") => "a resolução da janela",
        (Key::RenderScale, "75%" | "50%") => "mais rápido, mais suave",
        (Key::RenderScale, "40%") => "o mais rápido",
        (Key::FrameLimit, "Desligado") => "o mais rápido possível",
        (Key::FrameLimit, "30 fps") => "a taxa do próprio jogo",
        (Key::FrameLimit, "Taxa da tela") => "a da tela",
        (Key::Mix, "Mix do Jogo") => "a do original",
        (Key::Mix, "Mix Rock-n-Roll") => "música alta, sem torcida",
        (Key::Mix, "Mix Noturno") => "sem música, quieta",
        (Key::Mix, "Mix do Motor") => "sem música, motor alto",
        (Key::Mix, "Mix Personalizado") => "seus próprios controles",
        (Key::MusicPlays, "Aleatório") => "qualquer música em seguida",
        (Key::MusicPlays, "Em ordem") => "seguindo a lista",
        (Key::MusicPlays, "Uma música") => "repete a da linha Faixa",
        (Key::MusicPlays, "Desligado") => "sem música",
        (Key::CameraPreset, "Todas as predefinições") => "todas as câmeras de uma vez",
        (Key::Handling, "Original") => "as motos do MX Unleashed",
        (Key::Handling, "MX vs. ATV") => "arquivos de moto de um pacote de manobras",
        (Key::Handling, "Untamed") => "esses arquivos, etapas do Untamed",
        _ => "",
    }
}

/// A step `by` through `n` choices from `i`, round from either end.
fn cycle(i: usize, by: i32, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    (i as i64 + by as i64).rem_euclid(n as i64) as usize
}

/// Where `v` is in `all`, or the first.
fn at<T: PartialEq>(all: &[T], v: T) -> usize {
    all.iter().position(|x| *x == v).unwrap_or(0)
}

/// The way a press steps a row: left back, right and Cross on.
fn by(p: Press) -> i32 {
    if p.left { -1 } else { 1 }
}

/// A mod pack (P118): the tracks whose ids share a prefix, `mxvatv` for `mxvatv_nat13`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    pub prefix: String,
    pub name: String,
    pub tracks: usize,
}

/// A pack's name for its prefix: the importers' own, or the prefix.
pub fn pack_name(prefix: &str) -> String {
    match prefix {
        "mxvatv" => "MX vs. ATV Unleashed".into(),
        "untamed" => "MX vs. ATV Untamed".into(),
        "elev" => "Elevação Real".into(),
        "world" => "Mundos".into(),
        p => {
            let mut c = p.chars();
            c.next().map_or(String::new(), |f| f.to_ascii_uppercase().to_string() + c.as_str())
        }
    }
}

impl Screen {
    /// `--screen`'s word for a tab (P123): Settings' and the Garage's tabs by their names in lower
    /// case, `display` or `gear`, so every tab gets a `--shot`. The tabs that were screens of their
    /// own (graphics, audio, controls, camera) keep [`Screen::from_word`]'s words, which win.
    pub fn tab_from_word(w: &str) -> Option<(Screen, usize)> {
        // The `--screen` words stay the tabs' English names, as the CLI has always taken them;
        // the tabs themselves are drawn in pt-BR.
        const SETTINGS_WORDS: [&str; 6] = ["ride", "display", "graphics", "audio", "controls", "camera"];
        const GARAGE_WORDS: [&str; 3] = ["rider", "machines", "gear"];
        [(Screen::Settings, &SETTINGS_WORDS[..]), (Screen::Garage, &GARAGE_WORDS[..])]
            .into_iter()
            .find_map(|(s, tabs)| tabs.iter().position(|t| *t == w).map(|i| (s, i)))
            .or_else(|| MACHINES_WAS.contains(&w).then_some((Screen::Garage, TAB_MACHINES)))
    }
}

/// The prefix a mod track's id is in the pack of.
pub fn pack_of(id: &str) -> &str {
    id.split('_').next().unwrap_or(id)
}

impl Menu {
    /// The tabs a screen has.
    pub fn tabs(&self, screen: Screen) -> &'static [&'static str] {
        match screen {
            Screen::Settings => &SETTINGS_TABS,
            Screen::Garage => &GARAGE_TABS,
            _ => &[],
        }
    }

    /// The tab a screen is on.
    pub fn tab(&self, screen: Screen) -> usize {
        self.tab[screen.index()]
    }

    /// Whose rows the Player rows show, 0 for 1P: one for every page that has one.
    pub fn player(&self) -> usize {
        self.player
    }

    /// The page shown, or none on a screen that is not one.
    pub fn page(&self) -> Vec<Row> {
        self.screen().map_or_else(Vec::new, |s| self.page_of(s))
    }

    /// A screen's rows, on the tab it is on.
    pub fn page_of(&self, screen: Screen) -> Vec<Row> {
        let mut rows = match screen {
            Screen::Settings => match self.tab(screen) {
                TAB_RIDE => self.ride_rows(),
                TAB_DISPLAY => self.display_rows(),
                TAB_GRAPHICS => self.graphics_rows(),
                TAB_AUDIO => self.audio_page(),
                TAB_CONTROLS => self.control_rows(),
                _ => self.camera_page(),
            },
            Screen::Garage => self.garage_rows(),
            Screen::Modifiers => self.modifier_page(),
            Screen::Mods => self.mods_rows(),
            Screen::Original => self.original_rows(),
            Screen::Physics => self.physics_rows(),
            _ => Vec::new(),
        };
        // P277: each dropdown's choices with their short hints
        for r in rows.iter_mut().filter(|r| r.many() && r.tips.is_empty()) {
            let tips: Vec<&str> = r.choices.iter().map(|c| hint(r.key, c)).collect();
            if tips.iter().any(|t| !t.is_empty()) {
                r.tips = tips.into_iter().map(str::to_string).collect();
            }
        }
        rows
    }

    /// The open dropdown (P277): its row on the page shown and the choice it is on, while one is.
    pub fn listing(&self) -> Option<(usize, usize)> {
        let (screen, at, j) = self.listing?;
        (self.screen() == Some(screen) && self.cursor(screen) == at).then_some((at, j))
    }

    /// The cursor onto the open page's first row whose label starts with `label` (`--menu-row`, P317's
    /// shot of a row further down). Nothing where none does.
    pub fn point_at_row(&mut self, label: &str) {
        let Some(screen) = self.screen() else { return };
        // the pause's Garage (P326's shot): its tiles by name
        let rows = if screen == Screen::PauseGarage { self.pause_garage_rows() } else { self.page_of(screen) };
        // An exact label wins over a prefix: "Música" the slider and "Música" the song row.
        if let Some(at) = rows.iter().position(|r| r.selectable() && r.label == label).or_else(|| rows.iter().position(|r| r.selectable() && r.label.starts_with(label))) {
            self.cursor[screen.index()] = at;
        }
    }

    /// Open the dropdown of the row the cursor is on, if it is one (P277; `--open-list`'s, for a
    /// shot of an open list).
    pub fn open_list(&mut self) {
        let Some(screen) = self.screen() else { return };
        let at = self.cursor(screen);
        if let Some(r) = self.page_of(screen).get(at).filter(|r| r.listed()) {
            self.listing = Some((screen, at, r.now.unwrap_or(0)));
        }
    }

    /// One press while a dropdown is open (P277, opentennis's B498): up and down move round its
    /// choices, Cross picks the one it is on and closes it, Circle closes it as it was; nothing else.
    fn walk_list(&mut self, screen: Screen, p: Press) {
        let Some((at, j)) = self.listing() else {
            self.listing = None;
            return;
        };
        let Some(row) = self.page_of(screen).into_iter().nth(at).filter(Row::listed) else {
            self.listing = None;
            return;
        };
        if p.up || p.down {
            self.listing = Some((screen, at, cycle(j, if p.up { -1 } else { 1 }, row.choices.len())));
        } else if p.ok {
            self.listing = None;
            self.pick(&row, j);
        } else if p.back {
            self.listing = None;
        }
    }

    /// Choice `j` of a dropdown's `row` picked (P277): set as stepping onto it would set it. A choice
    /// that is only shown (the Preset's Custom), or One Song with no song to repeat, changes nothing.
    pub(super) fn pick(&mut self, row: &Row, j: usize) {
        if row.now == Some(j) || j >= row.choices.len() {
            return;
        }
        self.change_to(row, Press { ok: true, ..Press::default() }, Some(j));
    }

    /// Whether a screen is an option page.
    pub fn is_page(screen: Screen) -> bool {
        matches!(screen, Screen::Settings | Screen::Garage | Screen::Modifiers | Screen::Mods | Screen::Original | Screen::Physics)
    }

    fn player_row(&self, about: &str) -> Row {
        let names: Vec<String> = (1..=PLAYERS).map(|i| format!("{i}P")).collect();
        let mut r = Row::new(Key::Player, Kind::Player, "Jogador", about);
        r.value = names[self.player.min(PLAYERS - 1)].clone();
        r.now = Some(self.player.min(PLAYERS - 1));
        r.choices = names;
        r
    }

    fn ride_rows(&self) -> Vec<Row> {
        let changed = Knob::MENU
            .iter()
            .filter(|k| (0..SEATS_MAX).any(|s| self.settings.modifiers.get(s, **k) != game_sim::modifiers::ORIGINAL))
            .count()
            + self.wrecks_changed();
        let mut mods = Row::new(Key::Modifiers, Kind::Opens, "Modificadores do jogo", "Velocidade, aderência, gravidade, quedas e o resto, por jogador. As predefinições salvas também ficam aqui.");
        mods.value = match changed {
            0 => "Original".into(),
            n => format!("{n} alterados"),
        };
        // The Original Game page (P179), once a tab of Settings' own: Cross goes in, Circle back.
        let mut original = Row::new(
            Key::OriginalPage,
            Kind::Opens,
            "Jogo original",
            "O jogo como foi lançado, ou as melhorias do openmx: o interruptor geral e os dos controles, câmeras e marcadores. O Xis abre.",
        );
        original.value = self.original().label().into();
        // P191: only where there is an updater (the desktop's)
        let updates = UPDATER.get().map(|_| {
            Row::choice(Key::Updates, "Atualizações", &Updates::ALL.map(Updates::label), Updates::ALL.iter().position(|u| *u == self.settings.updates).unwrap_or(0), UPDATES_HELP)
        });
        let mut rows = vec![
            Row::on_off(Key::Bays, "Máquinas nas vagas", self.settings.bays, "As motos do pátio e o biplano ficam nas vagas deles, transparentes, e o aviso do original oferece eles quando você para do lado."),
            mods,
        ];
        rows.extend(self.trick_rows());
        rows.push(original);
        rows.extend(self.physics_switch_rows());
        rows.extend(updates);
        rows
    }

    /// The tricks' rows (MD16, MD77): Tricks, the original's or the trick packs', a switch for each
    /// pack in the folder, Handling, and with a pack in the folder the one Handling reads.
    fn trick_rows(&self) -> Vec<Row> {
        let s = &self.settings;
        let packs = self.trick_packs();
        let ids = self.trick_pack_ids();
        let on = s.trick_packs_on(&ids);
        let folder_off = (!s.mods).then_some("Precisa de um pacote de manobras na pasta de mods");
        let over = self.tricks_without_a_button();
        let warning = (over > 0).then(|| {
            let stunts = if over == 1 { "1 manobra".to_string() } else { format!("{over} manobras") };
            format!("{stunts} dos pacotes ligados ficam sem botão: além dos {} gestos", game_sim::trick::EXTRA_SLOTS)
        });
        let mut tricks = Row::choice(Key::Tricks, "Manobras", &Tricks::ALL.map(Tricks::label), Tricks::ALL.iter().position(|t| *t == s.tricks).unwrap_or(0), TRICKS_HELP);
        if s.tricks == Tricks::MxVsAtv && !packs.is_empty() {
            tricks.value = match on.len() {
                0 => "Nenhum ligado".into(),
                1 => packs.iter().find(|p| p.id == on[0]).map_or_else(|| on[0].clone(), |p| p.name.clone()),
                n => format!("{n} pacotes"),
            };
        }
        tricks.note = warning.clone();
        let mut rows = vec![tricks.off_if(folder_off.is_some(), folder_off.unwrap_or_default())];
        for (i, p) in packs.iter().enumerate() {
            let about = format!(
                "Pacote de manobras, {} manobras além das do piloto no Xis, no Quadrado e nas combinações deles. Pacotes ligados se somam: manobra que dois têm vale a do primeiro, nesta ordem.",
                p.extras.len()
            );
            let lit = on.contains(&p.id);
            let mut r = Row::on_off(Key::TrickPack(i), &p.name, lit, &about);
            r.note = if lit { warning.clone() } else { None }.or_else(|| Some(format!("tricks/{} na pasta de mods", p.id)));
            rows.push(r.off_if(folder_off.is_some(), folder_off.unwrap_or_default()));
        }
        // P226: MX vs. ATV's own two gyro options, which Untamed's steps read as well; the handling
        // itself is each player's, on the Garage's Bike tab (P315d)
        let handled = self.picks.0.iter().any(|p| p.handling_of(roster::BIKE).is_some());
        let why = if folder_off.is_some() { folder_off } else { (!handled).then_some("Só com a pilotagem MX vs. ATV ou Untamed: aba Máquinas da Garagem") };
        for (key, name, on, help) in [(Key::BrakeGyro, "Giro no freio", s.gyro.brake, BRAKE_GYRO_HELP), (Key::GasGyro, "Giro no acelerador", s.gyro.gas, GAS_GYRO_HELP)] {
            rows.push(Row::on_off(key, name, on, help).off_if(why.is_some(), why.unwrap_or_default()));
        }
        rows
    }

    /// How many of Wrecks and Air Wrecks are off the original's on (P175), for the Game Modifiers
    /// row's count.
    fn wrecks_changed(&self) -> usize {
        usize::from(!self.settings.wrecks) + usize::from(!self.settings.air_wrecks) + usize::from(self.settings.backwards_bail)
            + usize::from(self.settings.props_put_back)
    }

    /// The modifiers page's Wrecks and Air Wrecks (P175, from the Ride tab's P138 rows): the
    /// world's, one switch for every player as the room and the tape carry one, set by the host
    /// alone; Air Wrecks has nothing to switch with Wrecks off, and under the pause it takes as the
    /// pause closes, unless the ride holds it.
    fn wrecks_rows(&self) -> Vec<Row> {
        let host_only = self.mods_own().map(|_| "Do mundo: só o anfitrião define.");
        let mut wrecks = Row::on_off(Key::Wrecks, "Quedas", self.settings.wrecks, "Se um pouso forte derruba o piloto. Desligado, você sai pilotando de toda batida.");
        wrecks.world = true;
        wrecks.note = Some("Do mundo: um valor para todos os jogadores. Ligado é o jogo original.".into());
        let mut air = Row::on_off(Key::AirWrecks, "Quedas no ar", self.settings.air_wrecks, AIR_WRECKS_HELP);
        air.world = true;
        air.note = Some(match self.stack.first() {
            Some(Screen::Pause) => "As mudanças valem quando a pausa fechar.".into(),
            _ => "Do mundo: um valor para todos os jogadores. Ligado é o jogo original.".into(),
        });
        let air = air
            .off_if(!self.settings.wrecks, "As quedas estão desligadas")
            .off_if(self.air_held().is_some(), self.air_held().unwrap_or(""))
            .off_if(host_only.is_some(), host_only.unwrap_or(""));
        // S161's, not the original's: off is the original, and like Air Wrecks it is the world's.
        let mut back = Row::on_off(Key::BackwardsBail, "Pouso de costas", self.settings.backwards_bail, BACKWARDS_BAIL_HELP);
        back.world = true;
        back.note = Some(match self.stack.first() {
            Some(Screen::Pause) => "As mudanças valem quando a pausa fechar.".into(),
            _ => "Do mundo: um valor para todos os jogadores. Desligado é o jogo original.".into(),
        });
        // Held where Air Wrecks is (a played tape, an online room), for the same reasons.
        let back = back
            .off_if(!self.settings.wrecks, "As quedas estão desligadas")
            .off_if(self.air_held().is_some(), "A gravação ou a sala segura isso nesta pilotagem")
            .off_if(host_only.is_some(), host_only.unwrap_or(""));
        vec![Row::heading("Quedas"), wrecks.off_if(host_only.is_some(), host_only.unwrap_or("")), air, back]
    }

    /// The modifiers page's Props Put Back (S475): the world's, one switch for the ride's prop set,
    /// taken as the next ride starts or the pause closes (P394); held in an online room, where it
    /// stays off, and under a played tape's pause, where the tape switches it.
    fn props_rows(&self) -> Vec<Row> {
        let mut props = Row::on_off(Key::PropsPutBack, "Recolocar objetos", self.settings.props_put_back, PROPS_PUT_BACK_HELP);
        props.world = true;
        props.note = Some(match self.stack.first() {
            Some(Screen::Pause) => "As mudanças valem quando a pausa fechar.".into(),
            _ => "Do mundo. As mudanças valem na próxima pilotagem. Desligado é o jogo original.".into(),
        });
        let online = self.lobby.room.is_some() || self.guest;
        let props = props.off_if(self.air_held().is_some(), "A gravação ou a sala segura isso nesta pilotagem").off_if(online, "Desligado online");
        vec![Row::heading("Objetos"), props]
    }

    fn display_rows(&self) -> Vec<Row> {
        let s = &self.settings;
        let hud = Overlay::CHOICES.map(Overlay::label);
        let speed = Speedometer::ALL.map(Speedometer::label);
        let speed_off = (s.overlay == Overlay::None).then_some("O HUD está desligado");
        vec![
            Row::choice(Key::Hud, "HUD", &hud, at(&Overlay::CHOICES, s.overlay), "O que a pilotagem desenha sobre a imagem. O HUD é próprio do openmx, nítido em qualquer tamanho; Nenhum deixa a imagem limpa.")
                .tips(&["Nítido em qualquer tamanho", "Nada sobre a pilotagem"]),
            Row::choice(Key::Speedometer, "Velocímetro", &speed, at(&Speedometer::ALL, s.speedometer), "Como o HUD mostra sua velocidade: o número ou o mostrador.")
                .off_if(speed_off.is_some(), speed_off.unwrap_or("")),
            // V52: the radar alone, and the whole HUD's size about its corners.
            Row::on_off(Key::Minimap, "Minimapa", s.minimap, "O radar do HUD no canto. Desligado, some de todas as telas e o velocímetro fica.")
                .off_if(speed_off.is_some(), speed_off.unwrap_or("")),
            Row::slider(
                Key::HudScale,
                "Escala do HUD",
                format!("{}%", s.hud_scale),
                f32::from(s.hud_scale - HUD_SCALE_MIN) / f32::from(HUD_SCALE_MAX - HUD_SCALE_MIN),
                "O tamanho do HUD inteiro, cada peça no seu canto. 100% é o original.",
            )
            .off_if(s.overlay == Overlay::None, "O HUD está desligado"),
            // P176: opentennis's Aspect Ratio, the Picture departure's switch.
            Row::choice(Key::AspectRatio, "Proporção da tela", &Picture::ALL.map(Picture::label), at(&Picture::ALL, s.picture), ASPECT_HELP),
            // P281: opentennis's Button Icons, Auto by default.
            Row::choice(Key::ButtonIcons, "Ícones dos botões", &ButtonIcons::ALL.map(ButtonIcons::label), at(&ButtonIcons::ALL, s.button_icons), super::pads::HELP),
            // P390: photo mode's pictures taken on their own, as MXA's player shots are.
            Row::heading("Fotos automáticas"),
            Row::on_off(Key::AutoPhoto(0), "Quedas", s.auto_photos.wrecks, "Uma foto de cada queda, um instante depois que o piloto sai da moto, salva na pasta de fotos sem o HUD."),
            Row::on_off(Key::AutoPhoto(1), "Manobras pousadas", s.auto_photos.tricks, "Uma foto de cada manobra que você pousa, ao pousar, salva na pasta de fotos sem o HUD."),
            Row::on_off(Key::AutoPhoto(2), "Resultados da corrida", s.auto_photos.results, "Uma foto da tela de resultados depois de cada corrida, salva na pasta de fotos."),
        ]
    }

    /// The Graphics tab (P128): each graphics setting once, under the group it is in. The Original
    /// tab's graphics sub-switches (P126) are here and not there: Draw Distance is its fog, and
    /// Leaves its own row (Plant Detail left on 2026-10-29: ours alone). Picture Shape went to the
    /// Display tab as Aspect Ratio (P176).
    fn graphics_rows(&self) -> Vec<Row> {
        let s = &self.settings;
        let scales = RenderScale::ALL.map(RenderScale::label);
        let limits: Vec<String> = FrameLimit::ALL.iter().map(|f| f.label()).collect();
        let limits: Vec<&str> = limits.iter().map(String::as_str).collect();
        // P223: the preset over every row it sets; Custom is only ever shown.
        let presets = super::video::row_labels();
        let preset_at = super::video::row_at(s);
        let mut preset = Row::choice(
            Key::VideoPreset,
            "Predefinição",
            &presets,
            preset_at,
            "Define todas as linhas abaixo que custam fps. Automático escolhe para este aparelho e, nos primeiros segundos de cada pilotagem, reduz até acompanhar a tela. Mudar uma linha na mão desliga o Automático.",
        );
        if preset_at == presets.len() - 1 {
            preset.note = Some("Linhas definidas na mão. Apertar volta para Automático.".into());
        }
        vec![
            preset,
            Row::heading("Mundo"),
            self.fog_row(),
            self.departure_row(Departure::Foliage),
            self.departure_row(Departure::Textures),
            // MD9: a combined world's sky and light, one for all of it or each map its own.
            Row::choice(
                Key::WorldSky,
                "Céu do mundo",
                &WorldSky::ALL.map(WorldSky::label),
                at(&WorldSky::ALL, s.world_sky),
                "Para mundos combinados de vários mapas. Global mantém um céu e uma névoa em tudo, cada mapa ainda iluminado pelo seu sol; Por mapa dá a cada mapa seu próprio céu também, misturados onde se encontram.",
            )
            .tips(&["Um céu para o mundo inteiro", "Cada mapa o seu"]),
            Row::heading("Imagem"),
            // V83: the Original switch's too, but five choices to its two, as Draw Distance's three.
            Row::choice(
                Key::TextureFiltering,
                "Filtragem de texturas",
                &Filtering::ALL.map(Filtering::label),
                at(&Filtering::ALL, s.filtering),
                FILTERING_HELP,
            ),
            // V108 (user 2026-10-30): what casts, and how it is drawn, the Original switch's.
            Row::choice(Key::Shadows, "Sombras", &Shadows::ALL.map(Shadows::label), at(&Shadows::ALL, s.shadows), SHADOWS_HELP),
            Row::choice(
                Key::ShadowQuality,
                "Qualidade das sombras",
                &ShadowQuality::ALL.map(ShadowQuality::label),
                at(&ShadowQuality::ALL, s.shadow_quality),
                SHADOW_QUALITY_HELP,
            )
            .off_if(s.shadows == Shadows::Off, "As sombras estão desligadas"),
            Row::choice(
                Key::Detail,
                "Detalhe dos modelos",
                &super::video::Detail::ALL.map(super::video::Detail::label),
                at(&super::video::Detail::ALL, s.detail),
                "Completo desenha cada modelo com o detalhe que o jogo escolhe para a distância. Reduzido troca para os mais simples na metade da distância, o que é mais rápido.",
            ),
            // F114 (K89, user 2026-12-09): the original's 16-bit frame, off unless turned on.
            Row::on_off(Key::Colour16, "Cores de 16 bits", s.colour16, COLOUR16_HELP),
            Row::heading("Desempenho"),
            Row::choice(Key::RenderScale, "Escala de renderização", &scales, at(&RenderScale::ALL, s.render_scale), "Em quanto da resolução da janela o 3D é desenhado. Automático reduz quando o fps aperta e volta a subir quando sobra folga."),
            Row::on_off(Key::VSync, "VSync", s.vsync, "Espera a tela antes de mostrar um quadro. Sem cortes na imagem. Desligado desenha o mais rápido possível."),
            Row::choice(Key::FrameLimit, "Limite de FPS", &limits, at(&FrameLimit::ALL, s.frame_limit), "O máximo de quadros por segundo. Só a taxa da imagem; a pilotagem sempre roda nos 30 Hz do jogo."),
            Row::on_off(Key::ShowFps, "Mostrar FPS", s.show_fps, "A taxa de quadros no canto superior direito enquanto pilota, atualizada duas vezes por segundo."),
        ]
    }

    /// The Fog slider (P276, user 2026-11-03): the original's haze and far clip at its left end, the
    /// same further out to the right, and the whole map past them. Over a ride it shows how far that
    /// is on this track, in feet.
    fn fog_row(&self) -> Row {
        let g = self.settings.graphics;
        let at = Graphics::SLIDER.iter().position(|s| *s == g).unwrap_or(0);
        let value = match (g.multiple(), self.ride_fog.filter(|_| self.stack.first() == Some(&Screen::Pause))) {
            (Some(k), Some(end)) => format!("{} · {} pés", graphics_label(g), thousands((k * end).round() as u64)),
            _ => graphics_label(g).to_string(),
        };
        let mut r = Row::slider(
            Key::DrawDistance,
            "Névoa",
            value,
            at as f32 / (Graphics::SLIDER.len() - 1) as f32,
            "Até onde vão a névoa e a distância de desenho. Original é a do jogo; cada passo para a direita é a mesma névoa mais longe, até dezesseis vezes mais, depois Mapa inteiro, que desenha tudo com só uma névoa leve ao longe.",
        );
        r.note = Some(match g.multiple() {
            Some(k) if k <= 1.0 => "A névoa do jogo original.".into(),
            Some(k) => format!("{} vezes mais longe que a original.", k as u32),
            None => "Sem fim da névoa: o mapa inteiro, em tudo.".into(),
        });
        r
    }

    /// The Original Game page (P126, the Ride tab's since P179): the master switch, and every
    /// departure's own under it but the Graphics tab's.
    fn original_rows(&self) -> Vec<Row> {
        let mut master = Row::choice(
            Key::Original,
            "Jogo original",
            &["Desligado", "Ligado"],
            0,
            "Ligado volta tudo ao jogo original: controles, câmeras, névoa, folhas, proporção da tela, filtragem de texturas e sombras; o HUD continua o do openmx. Cada interruptor abaixo pode ser definido sozinho, a névoa, as folhas, a filtragem e as sombras na aba Gráficos, e a proporção na aba Tela. A pilotagem em si é a original de qualquer jeito; os Modificadores do jogo mudam ela.",
        )
        .tips(&["Todas as melhorias ligadas", "O jogo como foi lançado"]);
        match self.original() {
            Original::Off => {}
            Original::On => (master.now, master.value) = (Some(1), "Ligado".into()),
            Original::Mixed => {
                (master.now, master.value) = (None, Original::Mixed.label().into());
                master.note = Some("Alguns interruptores abaixo são do original e outros são nossos.".into());
            }
        }
        let mut rows = vec![master, Row::heading("Melhorias")];
        for d in Departure::ALL.into_iter().filter(|d| d.tab() == TAB_RIDE) {
            rows.push(self.departure_row(d));
        }
        rows
    }

    /// A departure's own switch, Mixed where only some players are on the original's.
    fn departure_row(&self, d: Departure) -> Row {
        let mut r = Row::choice(Key::Departure(d), d.label(), &d.choices(), usize::from(self.is_original(d)), d.about());
        if !self.is_original(d) && self.some_original(d) {
            (r.now, r.value) = (None, Original::Mixed.label().into());
            r.note = Some("Alguns jogadores estão no original. Apertar define todos os jogadores.".into());
        }
        r
    }

    /// Music Plays' choice for the setting: One Song for a song's id.
    fn plays(&self) -> usize {
        match self.settings.music.as_str() {
            "" | "shuffle" => 0,
            "order" => 1,
            "off" => 3,
            _ => PLAYS_ONE,
        }
    }

    fn audio_page(&self) -> Vec<Row> {
        let s = &self.settings;
        let mixes = Mix::ALL.map(Mix::label);
        let at = Mix::ALL.iter().position(|m| *m == s.mix).unwrap_or(0);
        let mut rows = vec![Row::choice(Key::Mix, "Predefinição de áudio", &mixes, at, "As mixagens originais definem os seis controles de uma vez. Mover qualquer controle vira um Mix Personalizado, que fica salva.")];
        let l = s.levels();
        for (i, label, about) in LEVELS {
            let mut r = Row::slider(Key::Level(i), label, l[i].to_string(), f32::from(l[i]) / f32::from(VOLUME_MAX), about);
            if s.mix != Mix::Custom {
                r.note = Some("Mover isto vira um Mix Personalizado.".into());
            }
            rows.push(r);
        }
        rows.extend(self.songs_from_rows());
        // Every game off is the music off (P317), not a shuffle of nothing.
        let none = self.no_music_games();
        rows.push(Row::heading("Trilha sonora"));
        let mut plays = Row::choice(Key::MusicPlays, "Reprodução da música", &PLAYS, self.plays(), "Como a próxima música é escolhida. Uma música repete a música abaixo.");
        if none {
            plays.value = "Desligado".into();
        }
        rows.push(plays.off_if(none, "Todos os jogos em Músicas de estão desligados, então a música está desligada"));
        let one = self.plays() == PLAYS_ONE;
        let mut song = Row::new(Key::Song, Kind::Choice, "Faixa", "A música que Uma música repete, dos jogos em Músicas de.");
        song.choices = self.music_choices.iter().map(|(_, l)| l.clone()).collect();
        song.now = if one { self.music_choices.iter().position(|(id, _)| *id == s.music) } else { None };
        song.value = match (one, song.now) {
            (true, Some(i)) => song.choices[i].clone(),
            (true, None) if s.music.contains(':') => "O jogo dela está desligado".into(),
            (true, None) => self.song_label(&s.music),
            _ => self.music_now.as_deref().or(self.song_at()).map_or("Nenhuma".into(), |id| self.song_label(id)),
        };
        self.song_headings(&mut song);
        rows.push(song.off_if(!one, "Só com Reprodução da música: Uma música").off_if(none, "A música está desligada"));
        let off = s.music == "off" || none;
        let mut skip = Row::action(Key::SkipSong, "Pular música", "Vai para a próxima música.").off_if(off, "A música está desligada");
        if let Some(now) = &self.music_now {
            skip.value = self.song_label(now);
        }
        rows.push(skip);
        rows.push(Row::action(Key::BackSong, "Música anterior", "Volta para a música anterior a esta.").off_if(off, "A música está desligada"));
        rows.push(match self.music_held {
            true => Row::action(Key::HoldMusic, "Tocar música", "A música está pausada. Continua de onde parou."),
            false => Row::action(Key::HoldMusic, "Pausar música", "Segura a música onde está, até Tocar música."),
        }
        .off_if(off, "A música está desligada"));
        rows
    }

    /// Whether a game's songs play (P317): a music pack's while the mods folder is read and the pack
    /// is not in `mods_off`, the disc's and the folder's while `music_off` does not name them.
    pub fn music_game_on(&self, g: &super::MusicGame) -> bool {
        match g.pack {
            true => self.settings.mods && !self.settings.mods_off.contains(&g.key),
            false => !self.settings.music_off.contains(&g.key),
        }
    }

    /// Every game under Songs From is off (P317), which is the music off.
    pub fn no_music_games(&self) -> bool {
        !self.music_games.is_empty() && !self.music_games.iter().any(|g| self.music_game_on(g))
    }

    /// Songs From (P317): one switch per game the songs come from, in [`Menu::music_games`]' order —
    /// the disc, each music pack, the music folder — named as players know it, with its songs. None
    /// before the shell lists them.
    fn songs_from_rows(&self) -> Vec<Row> {
        if self.music_games.is_empty() {
            return Vec::new();
        }
        let mut rows = vec![Row::heading("Músicas de")];
        for (i, g) in self.music_games.iter().enumerate() {
            let songs = if g.songs == 1 { "1 música".to_string() } else { format!("{} músicas", g.songs) };
            let label = format!("{} \u{b7} {songs}", g.name);
            let about = match (g.pack, g.key.as_str()) {
                (true, _) => format!("As músicas de {} na Reprodução da música e em Música, do pacote de música dele. Desligado, ficam de fora.", g.name),
                (false, "folder") => "Seus arquivos .wav na pasta de músicas, para o controle Trilhas do usuário. Desligado, ficam de fora.".to_string(),
                _ => format!("As músicas próprias de {}. Desligado, ficam de fora.", g.name),
            };
            let mut r = Row::on_off(Key::MusicGame(i), &label, self.music_game_on(g), &about);
            if g.pack {
                r.note = Some(format!("music/{} na pasta de mods", g.key));
                r = r.off_if(!self.settings.mods, "A pasta de mods está desligada");
            }
            rows.push(r);
        }
        rows
    }

    /// The Song row's list under game headings (P317, P317a): with more than one game's songs, a
    /// heading line naming each game over its first song, and the songs without their game, which
    /// the heading says.
    fn song_headings(&self, song: &mut Row) {
        let games: Vec<Option<&super::MusicGame>> = self
            .music_choices
            .iter()
            .map(|(id, _)| {
                let (key, pack) = song_game(id);
                self.music_games.iter().find(|g| g.key == key && g.pack == pack)
            })
            .collect();
        let mut named: Vec<&str> = games.iter().flatten().map(|g| g.key.as_str()).collect();
        named.dedup();
        if named.len() < 2 {
            return;
        }
        let mut last = None;
        song.heads = games
            .iter()
            .map(|g| {
                let here = g.map(|g| (g.key.as_str(), g.pack));
                let first = here != last;
                last = here;
                g.filter(|_| first).map_or(String::new(), |g| g.name.clone())
            })
            .collect();
        for (c, g) in song.choices.iter_mut().zip(&games) {
            if let Some(cut) = g.and_then(|g| c.strip_suffix(&format!(" ({})", g.name))) {
                *c = cut.to_string();
            }
        }
    }

    /// Whether more than one seat is set up (P81): the Controls tab has its Player row only then, and
    /// is 1P's alone otherwise.
    pub fn many_seats(&self) -> bool {
        self.seated.max(self.riders) > 1
    }

    /// The seat the Controls tab's rows change: the Player row's, or 1P's when it has none.
    pub fn control_seat(&self) -> usize {
        if self.many_seats() { self.player.min(SEATS - 1) } else { 0 }
    }

    /// The Controls tab shows the keyboard's keys rather than the pad (P178): its seat rides the
    /// keyboard, not a pad.
    pub fn controls_on_keys(&self) -> bool {
        self.keys_seat == Some(self.control_seat())
    }

    fn control_rows(&self) -> Vec<Row> {
        let c = &self.controls;
        let p = self.control_seat();
        let first = p != 0;
        let pad = c.pad.clone().or_else(|| self.pad_kept.clone());
        let mut device = match &pad {
            Some(d) => Row::choice(Key::Controller, "Controle", &["Primeiro encontrado", d], usize::from(c.pad.is_some()), "Em qual aparelho este jogador pilota."),
            None => Row::choice(Key::Controller, "Controle", &["Primeiro encontrado"], 0, "Em qual aparelho este jogador pilota."),
        };
        device = device.off_if(first, "Os outros jogadores usam o controle com que entraram").off_if(!first && pad.is_none(), "Indique um aparelho no controls.txt");
        let map = if c.pressure.is_empty() { self.pressure_kept.clone() } else { Some(c.pressure.clone()) };
        let mut pressure = match &map {
            Some(m) => Row::choice(Key::Pressure, "Eixos de pressão", &["Nenhum", m], usize::from(!c.pressure.is_empty()), "Mapeia os eixos analógicos do controle para os botões sensíveis à pressão do PS2."),
            None => Row::choice(Key::Pressure, "Eixos de pressão", &["Nenhum"], 0, "Mapeia os eixos analógicos do controle para os botões sensíveis à pressão do PS2."),
        };
        pressure = pressure.off_if(first, "Os outros jogadores usam o controle com que entraram").off_if(!first && map.is_none(), "Indique um mapa no controls.txt");
        // One choice for the bike (P81): New, or Original with the original's controller presets
        // inside it. The throttle is no row: each layout's gas is its own.
        let choices = control_choices();
        let names: Vec<String> = choices.iter().map(|(l, n)| controls_label(*l, *n)).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let preset = if c.layouts[p] == Layout::Original { c.presets[p] } else { 0 };
        let now = choices.iter().position(|ch| *ch == (c.layouts[p], preset)).unwrap_or(0);
        let tips = ["R2 acelera, L2 freia", "Xis acelera, Quadrado freia", "A segunda predefinição do disco", "A terceira", "A quarta"];
        let bike = Row::choice(
            Key::BikeLayout,
            "Esquema de botões",
            &names,
            now,
            "Novo: R2 acelera e L2 freia, conforme o quanto são apertados. Original: os botões do disco, em qualquer uma das quatro predefinições de controle dele.",
        )
        .tips(&tips);
        // The new layout's keyboard (P207): which keys, not which buttons, so the original's layout,
        // which keeps the keyboard it always had, has no say in it.
        let keyboard = Row::choice(
            Key::Keyboard,
            "Teclado",
            &["Moderno", "Linha central"],
            usize::from(c.home_row_keys),
            "Moderno: W acelera, S freia, A e D viram, I e K inclinam, Shift é a embreagem, F, G e E são as manobras, R respawna, como nos jogos de MX atuais. Linha central: J acelera e K freia, WASD e YUIO são os analógicos.",
        )
        .tips(&["W acelera, S freia", "J acelera, K freia"])
        .off_if(c.layouts[p] == Layout::Original, "O esquema original mantém o teclado dele");
        // The plane's stick (P50, P69): the hint under the cursor says what the choice it is on does.
        let planes = Layout::ALL.map(Layout::plane_label);
        let plane_now = usize::from(c.planes[p] == Layout::Original);
        let hints = [
            "Normal: para baixo levanta a frente, sempre em relação ao avião, em qualquer inclinação e de cabeça para baixo.",
            "Como o original: o analógico do disco, que para de inclinar o avião enquanto ele está de lado.",
        ];
        let plane = Row::choice(Key::PlaneLayout, "Analógico do avião", &planes, plane_now, hints[plane_now])
            .tips(&["Em relação ao avião", "Morto de lado"]);
        // The d-pad's job (P129): the session markers', or the original's ride and trick gestures.
        let markers = Row::choice(
            Key::Markers,
            "Marcadores",
            &["Ligado", "Desligado"],
            usize::from(!self.settings.markers[p.min(SEATS_MAX - 1)]),
            "Ligado: o direcional salva e volta para os marcadores, e o analógico esquerdo sozinho vira e faz manobras. Desligado: o direcional vira, inclina e faz manobras como no original.",
        );
        // Untamed's analogue preload (P367): a pad axis, or none bound, as Untamed ships.
        let axes = PreloadAxis::ALL.map(PreloadAxis::label);
        let preload_now = PreloadAxis::ALL.iter().position(|a| *a == self.settings.preload_axes[p.min(SEATS_MAX - 1)]).unwrap_or(0);
        let preload = Row::choice(Key::PreloadAxis, "Eixo de pré-carga", &axes, preload_now, PRELOAD_AXIS_HELP)
            .tips(&["Como o Untamed vem", "Puxe o analógico esquerdo para trás", "Empurre o analógico esquerdo para a direita", "Puxe o analógico direito para trás", "Empurre o analógico direito para a esquerda"]);
        // Which stick leans (P386): the original's one, or the right stick beside the left's steer.
        let sticks = Row::choice(Key::Sticks, "Analógicos", &["Um analógico", "Dois analógicos"], usize::from(self.settings.dual_sticks[p.min(SEATS_MAX - 1)]), STICKS_HELP)
            .tips(&["Analógico esquerdo vira e inclina", "Analógico direito inclina, R3 olha para trás"]);
        let mut rows = Vec::new();
        if self.many_seats() {
            rows.push(self.player_row("De quem são os controles que estas linhas mudam. O controle de cada jogador mantém os seus."));
        }
        rows.extend([
            bike,
            keyboard,
            plane,
            markers,
            preload,
            sticks,
            Row::choice(
                Key::Nintendo,
                "Nintendo A/B",
                &["Pela posição", "Pelo rótulo"],
                usize::from(!c.nintendo_positions),
                "Pela posição: o botão de baixo confirma, como em qualquer outro controle. Pelo rótulo: o A confirma, como no Switch.",
            ),
            device,
            pressure,
            Row::on_off(
                Key::Vibration,
                "Vibração",
                self.settings.vibration,
                "Se o controle vibra quando o piloto cai, como o original fazia. Vale para o controle de todos os jogadores. Ligado é o jogo original.",
            ),
        ]);
        rows.push(Row::heading("Experimental"));
        rows.push(self.dead_zone_row());
        rows
    }

    /// The seat the Controls tab's dead zone row sets (I8): a guest's own, the Player row's with
    /// more than one, and with one player every seat's (`None`), as the modifiers page's All Players.
    fn dead_zone_seat(&self) -> Option<usize> {
        match self.mods_own() {
            Some(s) => Some(s),
            None if self.many_seats() => Some(self.control_seat().min(SEATS_MAX - 1)),
            None => None,
        }
    }

    /// The Controls tab's Stick Dead Zone row (I8): off, the original's ±0.30, or a narrower one.
    /// It is a modifier ([`Knob::StickDeadZone`]), so a tape, a preset and a lobby carry it as they
    /// carry the rest, and changed under the pause it takes as the pause closes.
    fn dead_zone_row(&self) -> Row {
        let knob = Knob::StickDeadZone;
        let ring = dead_zone_ring();
        let names: Vec<String> = ring.iter().map(|&v| knob.shown(v)).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let v = self.settings.modifiers.get(self.dead_zone_seat().unwrap_or(0), knob);
        let now = ring.iter().position(|&z| z == v).unwrap_or(0);
        let lock = self.mods_held().map(str::to_string).or(self.knob_held(knob).map(str::to_string));
        Row::choice(
            Key::DeadZone,
            "Zona morta do analógico",
            &names,
            now,
            "Experimental. Quanto o analógico se move antes de o piloto responder. Desligado é o jogo original: os primeiros 0,30 do curso não fazem nada. \
             Uma zona menor deixa passar correções pequenas. Muda a pilotagem, então a gravação registra, e online a de cada jogador vai para todas as máquinas.",
        )
        .off_if(lock.is_some(), lock.as_deref().unwrap_or(""))
    }

    fn camera_page(&self) -> Vec<Row> {
        let seat = self.camera_seat();
        let v = self.settings.cameras[seat];
        let set = &self.settings.camera_sets[seat];
        let mut rows = vec![self.player_row("De quem é a câmera que estes controles movem. Jogadores em tela dividida têm cada um a sua.")];
        let picked = self.camera_picked();
        let mut choices = vec!["Todas as predefinições".to_string()];
        choices.extend(self.camera_choices().iter().map(cameras::Pick::label));
        let mut r = Row::new(Key::CameraPreset, Kind::Choice, "Predefinição", "Qual câmera os controles abaixo movem: todas de uma vez, ou uma predefinição sozinha. Uma predefinição que você não mexeu segue Todas as predefinições.");
        r.now = Some(if picked.is_some() { self.camera_pick } else { 0 });
        r.value = choices[r.now.unwrap_or(0)].clone();
        let lone = choices.len() == 1;
        r.choices = choices;
        rows.push(r.off_if(lone, "As predefinições de câmera do disco não foram lidas, e você não tem nenhuma sua."));
        let meter = |slider: usize, v: i32| {
            let (lo, hi) = match slider {
                0 => (i32::from(CAMERA_FOV.0), i32::from(CAMERA_FOV.1)),
                _ => (i32::from(CAMERA_SHARE.0), i32::from(CAMERA_SHARE.1)),
            };
            (v - lo) as f32 / (hi - lo) as f32
        };
        match &picked {
            None => {
                for (i, (label, about)) in CAMERAS.iter().enumerate() {
                    let mut r = Row::slider(Key::Camera(i), label, v.label(i), meter(i, v.get(i)), about);
                    r.note = Some("O Xis volta para o original.".into());
                    rows.push(r);
                }
                rows.push(Row::action(Key::CameraDefault, "Restaurar padrão", "Volta aos padrões desta versão para este jogador."));
                rows.push(Row::action(Key::CameraOriginal, "Restaurar original", "Volta à câmera do disco para este jogador."));
            }
            Some(pick) => {
                let look = self.camera_look(pick);
                for (i, (label, about)) in PRESET_CAMERAS.iter().enumerate() {
                    let (lo, hi) = cameras::Look::span(i);
                    let meter = (look.get(i) - lo) as f32 / (hi - lo) as f32;
                    let mut r = Row::slider(Key::CameraOwn(i), label, look.label(i), meter, about);
                    r.note = Some("O Xis volta para o original.".into());
                    rows.push(r);
                }
                if pick.custom {
                    rows.push(Row::action(Key::CameraDelete, "Excluir predefinição", "Esquece esta predefinição sua."));
                } else {
                    rows.push(
                        Row::action(Key::CameraFollow, "Igual a todas as predefinições", "Esta predefinição volta aos números de Todas as predefinições.")
                            .off_if(set.own_of(pick.machine, &pick.name).is_none(), "Já está nos números de Todas as predefinições."),
                    );
                }
            }
        }
        rows.push(
            Row::action(
                Key::CameraSave,
                "Salvar como nova predefinição",
                "Guarda esta predefinição, enquadrada como está agora, com um nome seu: o botão de câmera chega nela depois das do disco. Em Todas as predefinições, a predefinição com que as pilotagens deste jogador começam, como Todas as predefinições enquadra.",
            )
            .off_if(self.camera_to_save().is_none(), "As predefinições de câmera do disco não foram lidas, e você não tem nenhuma sua."),
        );
        let overs: Vec<String> = self.camera_over_choices().iter().map(cameras::Pick::label).collect();
        let about = "O que Salvar como nova predefinição guardaria, escrito por cima de uma predefinição sua no lugar e com o nome dela. Esquerda e direita escolhem qual; o Xis pergunta antes.";
        let over = match overs.is_empty() {
            true => Row::choice(Key::CameraSaveOver, "Salvar por cima", &["Nenhuma sua"], 0, about),
            false => {
                let names: Vec<&str> = overs.iter().map(String::as_str).collect();
                Row::choice(Key::CameraSaveOver, "Salvar por cima", &names, self.camera_over, about)
            }
        };
        rows.push(over.off_if(overs.is_empty(), "Você não tem predefinição sua nesta máquina para salvar por cima."));
        let cycles: Vec<&str> = cameras::Cycle::ALL.iter().map(|c| c.label()).collect();
        rows.push(
            Row::choice(Key::CameraCycle, "Botão de câmera", &cycles, at(&cameras::Cycle::ALL, set.cycle), "Pelo que o botão de câmera passa: as predefinições do disco, as do disco e depois as suas, ou as suas no lugar das do disco.")
                .tips(&["Só as predefinições do disco.", "As do disco, depois as suas.", "Só as suas, enquanto você tiver alguma para esta máquina."]),
        );
        rows.push(Row::heading("Primeira pessoa"));
        let fp = self.settings.fp_adjust[seat];
        for (i, (label, about)) in FIRST_PERSON.iter().enumerate() {
            let (lo, hi) = FpTrim::span(i);
            let meter = (fp.get(i) - lo) as f32 / (hi - lo) as f32;
            let mut r = Row::slider(Key::FirstPerson(i), label, fp.label(i), meter, about);
            r.note = Some("O Xis volta para o original.".into());
            rows.push(r);
        }
        rows
    }

    /// The pick the Garage shows (P213): the seat its Player row is on, while it is the screen.
    pub fn garage_pick(&self) -> Option<&roster::Pick> {
        (self.screen() == Some(Screen::Garage)).then(|| self.garages.get(self.garage_seat()).map(|g| &g.pick)).flatten()
    }

    /// The picks one step left and one right of the Garage row under the cursor (P258), for the
    /// stage to dress ahead of the press. None off the Garage, or on a row the stage does not show.
    pub fn garage_neighbours(&self) -> Vec<roster::Pick> {
        if let Some(paints) = self.tile_neighbours() {
            return paints;
        }
        let Some(pick) = self.garage_pick() else { return Vec::new() };
        let Some(g) = self.garages.get(self.garage_seat()) else { return Vec::new() };
        let page = self.page_of(Screen::Garage);
        let Some(Key::Garage(row)) = page.get(self.cursor(Screen::Garage)).map(|r| r.key) else { return Vec::new() };
        let Some(at) = roster::ROWS.iter().position(|r| *r == row) else { return Vec::new() };
        [1, -1]
            .into_iter()
            .filter_map(|by| {
                let mut next = g.clone();
                next.row = at;
                next.turn(&self.catalogue, by);
                (next.pick != *pick).then_some(next.pick)
            })
            .collect()
    }

    /// The flier kind the Garage's stage shows on its machine picker (P315a, P341): the kind whose
    /// tile is under the cursor. None off a flier's tile, where the stage shows the bike.
    fn garage_flier_kind(&self) -> Option<String> {
        self.garage_tile_flier()
    }

    /// Whether the Garage is on its machine picker (P315c).
    pub(super) fn on_machines(&self) -> bool {
        self.screen() == Some(Screen::Garage) && self.tab(Screen::Garage) == TAB_MACHINES
    }

    /// The stage's arrows on the machine picker (P315a, P341), `-1` left or `1` right: the lit
    /// tile's next livery as L1 and R1 step it, or off a tile the seat's bike's next paint.
    /// Whether there was one to step.
    pub(super) fn step_garage_machine(&mut self, by: i32) -> bool {
        if self.garage_flier().is_some() {
            return self.step_garage_flier(by);
        }
        if self.garage_tile().is_some() {
            return self.turn_tile(by);
        }
        let seat = self.garage_seat();
        let Some(at) = roster::ROWS.iter().position(|r| *r == roster::Row::Livery) else { return false };
        let Some(g) = self.garages.get_mut(seat) else { return false };
        let (was, row) = (g.pick.clone(), g.row);
        g.row = at;
        g.turn(&self.catalogue, by);
        g.row = row;
        let moved = g.pick != was;
        if moved {
            self.changed = true;
        }
        moved
    }

    /// The flier the Garage's stage turns on its Fliers tab (P315a): the seat's pick of the kind
    /// [`Menu::garage_flier_kind`] says, or, for a kind none of whose skins can fly, its first.
    pub fn garage_flier(&self) -> Option<&roster::Flier> {
        let kind = self.garage_flier_kind()?;
        let pick = self.garage_pick()?;
        roster::flier_of(self.garage_fliers(), pick, &kind).or_else(|| roster::flier_choices(self.garage_fliers(), &kind).first().copied())
    }

    /// The fliers one step either side of the shown one (P315a), for the stage to dress ahead.
    pub fn garage_flier_neighbours(&self) -> Vec<roster::Flier> {
        let (Some(kind), Some(pick), Some(shown)) = (self.garage_flier_kind(), self.garage_pick(), self.garage_flier()) else { return Vec::new() };
        [1, -1]
            .into_iter()
            .filter_map(|by| {
                let mut next = pick.clone();
                roster::step_flier(self.garage_fliers(), &mut next, &kind, by);
                roster::flier_of(self.garage_fliers(), &next, &kind).filter(|f| *f != shown).cloned()
            })
            .collect()
    }

    /// The stage's arrows on the Fliers tab (P315a), `-1` left or `1` right: the shown kind's next
    /// skin for the seat, as left and right on its row step it. Whether there was one to step.
    pub(super) fn step_garage_flier(&mut self, by: i32) -> bool {
        let Some(kind) = self.garage_flier_kind() else { return false };
        let seat = self.garage_seat();
        let offer = self.garage_fliers().to_vec();
        let Some(g) = self.garages.get_mut(seat) else { return false };
        let was = g.pick.clone();
        roster::step_flier(&offer, &mut g.pick, &kind, by);
        let moved = g.pick != was;
        if moved {
            self.changed = true;
        }
        moved
    }

    /// Where the Garage stands its pick in a `size` frame, in pixels: x, y, width, height. None off
    /// the Garage.
    pub fn garage_stage(&self, size: (usize, usize)) -> Option<[f32; 4]> {
        (self.screen() == Some(Screen::Garage)).then(|| super::screens::garage_stage(size))
    }

    /// The garage seat the Player row is on.
    pub(super) fn garage_seat(&self) -> usize {
        self.player.min(self.garages.len().saturating_sub(1))
    }

    fn garage_rows(&self) -> Vec<Row> {
        use roster::{Piece, Row as G};
        let seat = self.garage_seat();
        let value = |row: G| self.garages.get(seat).map_or(String::new(), |g| g.value(&self.catalogue, row));
        let row = |row: G, label: &str, about: &str| {
            let mut r = Row::new(Key::Garage(row), Kind::Choice, label, about);
            r.value = value(row);
            r
        };
        let mut rows = vec![self.player_row("De quem são este piloto e esta moto. Cada jogador num jogo local tem os seus.")];
        match self.tab(Screen::Garage) {
            0 => {
                let mut name = Row::new(Key::Garage(G::Name), Kind::Opens, "Nome", "Pintado nas costas da camisa e mostrado aos outros jogadores online. Abre o teclado na tela.");
                name.value = self.rider_name(seat);
                rows.push(name);
                let mut number = row(G::Number, "Número", "O número na placa e na camisa.");
                number.note = Some("O Xis digita um.".into());
                rows.push(number);
                rows.push(row(G::Rider, "Conjunto de equipamento", "De quem é o equipamento que o piloto usa: de uma marca, ou o de um profissional."));
                rows.push(row(G::Colours, "Cores", "As duas cores do piloto, usadas no equipamento abaixo."));
                rows.push(row(G::Outfit, "Camisa/Calça", "Uma escolha para os dois, pois vêm como conjunto."));
                let mut save = Row::new(Key::Garage(G::Preset), Kind::Action, "Salvar como predefinição", "Guarda este piloto, moto e equipamento com um nome, para a próxima sessão ou outro jogador.");
                save.value = value(G::Preset);
                save.note = Some("Esquerda e direita carregam um salvo.".into());
                rows.push(save);
            }
            // P341: the machines as a grid of tiles, the bike's setup under it.
            TAB_MACHINES => {
                rows.extend(super::tiles::tile_rows(&self.garage_tiles()));
                rows.push(Row::heading("Ajustes"));
                rows.push(row(G::Tier, "Modelo de pilotagem", "Física de Corrida, ou Física Pro: motos mais rápidas."));
                rows.push(self.handling_row(seat));
            }
            _ => {
                rows.push(row(G::Piece(Piece::Helmet), "Capacete", "O capacete, nas cores do piloto."));
                rows.push(row(G::Piece(Piece::Goggles), "Óculos", "Os óculos."));
                rows.push(row(G::Piece(Piece::Gloves), "Luvas", "As luvas."));
                rows.push(row(G::Piece(Piece::Boots), "Botas", "As botas."));
            }
        }
        rows
    }

    /// The handling a machine's row offers (P315d): the original's, then each trick pack's in the
    /// mods folder that lists bike files, as [`roster::handling_choices`] reads their manifests.
    /// None but the original's with the mods folder off.
    pub(super) fn handling_choices(&self) -> Vec<roster::HandlingChoice> {
        let packs: Vec<roster::HandlingPack> = match self.settings.mods {
            true => self.trick_packs().iter().map(|p| roster::HandlingPack { id: p.id.clone(), name: p.name.clone(), phy: p.phy }).collect(),
            false => Vec::new(),
        };
        roster::handling_choices(&packs, roster::BIKE)
    }

    /// The pack a pick naming none rides (P315d), as an older Handling From's First Pack On did:
    /// the first trick pack on.
    pub(super) fn first_handling_pack(&self) -> Option<String> {
        self.settings.trick_packs_on(&self.trick_pack_ids()).into_iter().next()
    }

    /// The Bike tab's Handling row (P315d): the seat's pick of how its bike handles, out of what the
    /// installed trick packs' manifests offer. With none offering, the original's alone, greyed with
    /// where the others come from.
    fn handling_row(&self, seat: usize) -> Row {
        let choices = self.handling_choices();
        let pick = self.garages.get(seat).map(|g| g.pick.clone()).unwrap_or_default();
        let first = self.first_handling_pack();
        let now = roster::handling_of(&choices, &pick, roster::BIKE, first.as_deref());
        let mut r = Row::new(Key::Handling, Kind::Choice, "Pilotagem", HANDLING_HELP);
        r.choices = choices.iter().map(|c| c.label.clone()).collect();
        r.now = choices.iter().position(|c| c == now);
        r.value = now.label.clone();
        r.note = Some(now.about.clone());
        let why = match (self.settings.mods, choices.len()) {
            (false, _) => Some("Precisa de um pacote de manobras na pasta de mods"),
            (true, 1) => Some("As do MX vs. ATV e do Untamed vêm em pacotes de manobras em tricks/ na pasta de mods"),
            _ => None,
        };
        r.off_if(why.is_some(), why.unwrap_or_default())
    }

    /// A seat's rider name as its Name row shows it: 1P's is the settings' name until the look has
    /// its own.
    pub(super) fn rider_name(&self, seat: usize) -> String {
        let look = self.garages.get(seat).map(|g| g.pick.look.name.clone()).unwrap_or_default();
        match (look.is_empty(), seat) {
            (false, _) => look,
            (true, 0) => self.settings.name.clone(),
            _ => "Nenhum".into(),
        }
    }

    /// The one seat whose modifiers a player who is not the host sees and sets (P134): an online
    /// guest's own (their machine's 1P, in the lobby and in the ride), or under the pause the seat
    /// whose pad opened it when that is not 1P. `None`: the host's page, every seat's.
    pub fn mods_own(&self) -> Option<usize> {
        let lobby_guest = self.lobby.room.is_some() && !self.lobby.hosting();
        // the ride's guest flag holds under its pause; the main menu after it is the next ride's
        let ride_guest = self.guest && self.stack.first() == Some(&Screen::Pause);
        match (ride_guest || lobby_guest, self.stack.first()) {
            (true, _) => Some(0),
            (false, Some(Screen::Pause)) if self.pauser != 0 => Some(self.pauser.min(SEATS_MAX - 1)),
            _ => None,
        }
    }

    /// Whose modifiers the Game Modifiers page sets now: one seat's, or `None` for every seat's
    /// (the host on All Players).
    pub fn mods_seat(&self) -> Option<usize> {
        match (self.mods_own(), self.mods_all) {
            (Some(s), _) => Some(s),
            (None, true) => None,
            (None, false) => Some(self.player.min(SEATS_MAX - 1)),
        }
    }

    /// Whose the page is, for its tag: `All` or `2P`.
    pub fn mods_whose(&self) -> String {
        self.mods_seat().map_or_else(|| "Todos".into(), |s| format!("{}P", s + 1))
    }

    /// The knobs that are not this page's to set: the world's for anyone but the host, and online
    /// the biplane's for a guest, every seat flying the host's.
    fn knob_held(&self, knob: Knob) -> Option<&'static str> {
        // P272: online rides have no helicopter to take (P289 carries the cars' to every seat's own).
        if knob.category() == Category::Kiowa && (self.guest || self.lobby.room.is_some()) {
            return Some("Pilotagens online ainda não têm Kiowa.");
        }
        // MD37d: the quad is offline only.
        if knob.category() == Category::Atv && (self.guest || self.lobby.room.is_some()) {
            return Some("Pilotagens online ainda não têm quadriciclo.");
        }
        // MD39c: MX vs. ATV's cars are offline only.
        if knob.category() == Category::MxvatvCars && (self.guest || self.lobby.room.is_some()) {
            return Some("Pilotagens online ainda não têm carro do MX vs. ATV.");
        }
        match self.mods_own() {
            None => None,
            Some(_) if !knob.per_seat() => Some("Do mundo: só o anfitrião define."),
            Some(_) if self.guest || self.lobby.room.is_some() => {
                (!game_sim::modifiers::online::seat_own(knob)).then_some("Online todo jogador voa no biplano do anfitrião: só o anfitrião define.")
            }
            Some(_) => None,
        }
    }

    /// A knob's value on the page: the seat's, or on All Players every seat's, `None` where they
    /// differ (Mixed).
    fn knob_value(&self, knob: Knob) -> Option<u16> {
        let m = &self.settings.modifiers;
        match self.mods_seat() {
            Some(s) => Some(m.get(s, knob)),
            None => {
                let v = m.get(0, knob);
                (0..SEATS_MAX).all(|s| m.get(s, knob) == v).then_some(v)
            }
        }
    }

    fn modifier_page(&self) -> Vec<Row> {
        let held = self.mods_held().map(str::to_string);
        let own = self.mods_own();
        let mut player = match own {
            // Not the host: their own seat, and nobody else's.
            Some(s) => {
                let mut r = self.player_row("Seus próprios modificadores. Os do mundo, e os de todo mundo, quem define é o anfitrião.");
                r.choices = vec![format!("{}P", s + 1)];
                (r.now, r.value) = (Some(0), r.choices[0].clone());
                r.off_if(true, "Só o anfitrião define os de outro jogador.")
            }
            None => {
                let mut r = self.player_row("De quem são estes modificadores. Todos os jogadores define os de todos de uma vez. Gravidade, resistência do ar e escala de tempo são do mundo, então são de todos.");
                r.choices.insert(0, "Todos os jogadores".into());
                let at = if self.mods_all { 0 } else { self.player.min(PLAYERS - 1) + 1 };
                (r.now, r.value) = (Some(at), r.choices[at].clone());
                r
            }
        };
        // When a change takes (P98): the ride under the pause's as it closes, else the next ride's.
        player.note = Some(match (self.stack.first(), &held) {
            (_, Some(why)) => why.clone(),
            (Some(Screen::Pause), None) => "As mudanças valem quando a pausa fechar.".into(),
            _ => "As mudanças valem na próxima pilotagem.".into(),
        });
        let mut rows = vec![player, self.mods_machine_row()];
        let category = self.mods_category();
        for knob in category.knobs() {
            let v = self.knob_value(knob);
            let shown = v.unwrap_or_else(|| self.settings.modifiers.get(0, knob));
            let meter = match knob {
                // Off sits past the highest limit (P137): a full meter.
                Knob::PlaneMaxG if shown == game_sim::modifiers::ORIGINAL => 1.0,
                _ => f32::from(shown.saturating_sub(knob.least())) / f32::from(knob.most() - knob.least()),
            };
            let value = v.map_or_else(|| "Misto".into(), |v| knob.shown(v));
            let mut r = Row::slider(Key::Knob(knob), knob.label(), value, meter, knob.blurb());
            r.world = !knob.per_seat();
            r.note = Some(
                match (r.world, v, knob) {
                    (true, _, _) => "Do mundo: um valor para todos os jogadores.",
                    (false, None, _) => "Os jogadores diferem. Um passo define todos a partir do 1P; o Xis volta todos.",
                    (false, Some(_), Knob::PlaneMaxG) if self.mods_seat().is_none() => "De todos os jogadores. Desligado é o jogo original.",
                    (false, Some(_), Knob::PlaneMaxG) => "Deste jogador. Desligado é o jogo original.",
                    (false, Some(_), _) if self.mods_seat().is_none() => "De todos os jogadores. 100% é o jogo original.",
                    _ => "Deste jogador. 100% é o jogo original.",
                }
                .into(),
            );
            let lock = held.as_deref().or(self.knob_held(knob));
            rows.push(r.off_if(lock.is_some(), lock.unwrap_or("")));
        }
        // The wrecks' switches are the rider's on the bike.
        if category == Category::Bike {
            rows.extend(self.wrecks_rows());
            rows.extend(self.props_rows());
        }
        rows.push(Row::heading("Predefinições"));
        let names: Vec<&str> = self.settings.presets.iter().map(|(n, _)| n.as_str()).collect();
        let none = names.is_empty();
        let whose = match self.mods_seat() {
            None => "de todos os jogadores",
            Some(_) => "deste jogador",
        };
        let load = match none {
            true => Row::choice(Key::LoadPreset, "Carregar predefinição", &["Nenhuma salva"], 0, "Um conjunto salvo de modificadores."),
            false => Row::choice(Key::LoadPreset, "Carregar predefinição", &names, self.mod_preset, &format!("Um conjunto salvo de modificadores, {whose}.")),
        };
        rows.push(load.off_if(none, "Nenhuma predefinição salva ainda").off_if(held.is_some(), held.as_deref().unwrap_or("")));
        rows.push(Row::action(Key::SavePreset, "Salvar predefinição", &format!("Nomeie e guarde o conjunto {whose}, com os do mundo. Qualquer jogador pode carregar.")));
        let over = match names.get(self.mod_preset.min(names.len().saturating_sub(1))) {
            Some(name) => format!("Salvar por cima de {name}"),
            None => "Salvar por cima".into(),
        };
        rows.push(
            Row::action(Key::SaveOverPreset, &over, &format!("Guarda o conjunto {whose}, com os do mundo, por cima da predefinição em que Carregar predefinição está, com o nome dela. Pergunta antes."))
                .off_if(none, "Nenhuma predefinição salva ainda")
                .off_if(held.is_some(), held.as_deref().unwrap_or("")),
        );
        rows.push(Row::action(Key::DeletePreset, "Excluir predefinição", "Esquece a predefinição em que Carregar predefinição está.").off_if(none, "Nenhuma predefinição salva ainda"));
        let reset = match self.mods_seat() {
            None => "Todos os modificadores de volta ao jogo original, Quedas e Quedas no ar ligadas.",
            Some(_) if own.is_some() => "Seus modificadores de volta ao jogo original.",
            Some(_) => "Os modificadores deste jogador de volta ao jogo original; os do mundo ficam.",
        };
        rows.push(Row::action(Key::ResetMods, "Restaurar original", reset).off_if(held.is_some(), held.as_deref().unwrap_or("")));
        rows
    }

    /// The categories the modifiers page's Machine row offers (P272): each machine the game has, then
    /// the world's. A mod machine's goes in here, while its addition is on, once it has knobs: MX vs.
    /// ATV's quad (P287) before the world's, while the Garage's Quad row picks one or the ride under
    /// the pause has one; MX vs. ATV's cars (P288) after it, on the same terms.
    pub fn mods_categories(&self) -> Vec<Category> {
        let mut all = Category::ALL.to_vec();
        if self.atv_on() {
            all.insert(all.len() - 1, Category::Atv);
        }
        if self.mxvatv_car_on() {
            all.insert(all.len() - 1, Category::MxvatvCars);
        }
        all
    }

    /// The MX vs. ATV car addition is on (MD39c): a car picked in settings' `mxvatv_car`, or under the
    /// pause a ride that offers one (`--mxvatv-car`).
    fn mxvatv_car_on(&self) -> bool {
        !self.settings.mxvatv_car.is_empty() || (self.stack.first() == Some(&Screen::Pause) && self.mxvatv_car.iter().any(|&a| a))
    }

    /// The quad addition is on (MD37d): a handling file picked on the Garage's Quad row, or under the
    /// pause a ride that offers one (`--atv`).
    fn atv_on(&self) -> bool {
        !self.settings.atv.is_empty() || (self.stack.first() == Some(&Screen::Pause) && self.atv.iter().any(|&a| a))
    }

    /// The category the modifiers page shows: the one picked, or the first if that one is gone.
    pub fn mods_category(&self) -> Category {
        let all = self.mods_categories();
        if all.contains(&self.mods_category) { self.mods_category } else { all[0] }
    }

    /// The Machine row (P272): whose knobs show under it, each choice saying how many of its own
    /// are off the original's.
    fn mods_machine_row(&self) -> Row {
        let all = self.mods_categories();
        let names: Vec<&str> = all.iter().map(|c| c.label()).collect();
        let now = all.iter().position(|c| *c == self.mods_category()).unwrap_or(0);
        let mut r = Row::choice(
            Key::ModsMachine,
            "Máquina",
            &names,
            now,
            "De quem são os modificadores abaixo: de uma máquina por vez, ou do mundo. Todos ficam guardados, mostrados ou não, e uma predefinição guarda todos.",
        );
        let m = &self.settings.modifiers;
        r.tips = all
            .iter()
            .map(|c| {
                let mut n = c.knobs().into_iter().filter(|&k| (0..SEATS_MAX).any(|s| m.get(s, k) != game_sim::modifiers::ORIGINAL)).count();
                if *c == Category::Bike {
                    n += self.wrecks_changed();
                }
                if n == 0 { "Original".into() } else { format!("{n} alterados") }
            })
            .collect();
        r
    }

    /// The category the page opens on (P272): under the pause, the machine the pausing player is on.
    fn mods_category_for_pause(&self) -> Option<Category> {
        use super::Machine as M;
        (self.stack.first() == Some(&Screen::Pause)).then(|| match self.up[self.pauser.min(SEATS_MAX - 1)] {
            M::Bike => Category::Bike,
            M::Atv if self.atv_on() => Category::Atv,
            M::Atv => Category::Bike,
            M::Biplane => Category::Biplane,
            M::Buggy | M::Monster | M::Baja => Category::Cars,
            M::Helicopter => Category::Kiowa,
            M::MxvatvCar if self.mxvatv_car_on() => Category::MxvatvCars,
            M::MxvatvCar => Category::Bike,
        })
    }

    /// The knobs a preset or a reset moves from the page: the seat's own, and the world's for the host.
    fn page_knobs(&self) -> Vec<Knob> {
        Knob::ALL.into_iter().filter(|&k| self.knob_held(k).is_none() && (k.per_seat() || self.mods_own().is_none())).collect()
    }

    /// Set `knob` to `to` from the page: every seat's on All Players (kept for the shell to take), the
    /// one seat's otherwise, the world's in row 0.
    fn set_knob(&mut self, knob: Knob, to: u16) {
        match (knob.per_seat(), self.mods_seat()) {
            (false, _) => self.settings.modifiers.set(0, knob, to),
            (true, Some(s)) => self.settings.modifiers.set(s, knob, to),
            (true, None) => {
                for s in 0..SEATS_MAX {
                    self.settings.modifiers.set(s, knob, to);
                }
                if !self.mods_all_set.contains(&knob) {
                    self.mods_all_set.push(knob);
                }
            }
        }
    }

    /// `from`'s values put on the page's seats (P134): on All Players the whole of it, seat by seat;
    /// on one seat that seat's row of it.
    fn load_mods(&mut self, from: &Mods) {
        for k in self.page_knobs() {
            match self.mods_seat() {
                None if k.per_seat() => {
                    (0..SEATS_MAX).for_each(|s| self.settings.modifiers.set(s, k, from.get(s, k)));
                    if !self.mods_all_set.contains(&k) {
                        self.mods_all_set.push(k);
                    }
                }
                Some(s) if k.per_seat() => self.settings.modifiers.set(s, k, from.get(s, k)),
                _ => self.settings.modifiers.set(0, k, from.get(0, k)),
            }
        }
    }

    /// The set Save Preset keeps, one player's (P143's [`preset_of`]): on one seat that seat's, on
    /// All Players 1P's (every seat's where they agree), with the world's.
    pub(super) fn preset_now(&self) -> Mods {
        preset_of(&self.settings.modifiers, self.mods_seat().unwrap_or(0))
    }

    /// Open the Original Game page (P179) from the Ride tab's row, on its master switch.
    pub(super) fn open_original(&mut self) {
        self.push(Screen::Original);
        self.cursor[Screen::Original.index()] = 0;
    }

    /// Open the Game Modifiers page on its Player row, from the Ride tab, the pause or the lobby.
    pub(super) fn open_modifiers(&mut self) {
        if let Some(c) = self.mods_category_for_pause() {
            self.mods_category = c;
        }
        self.push(Screen::Modifiers);
        self.cursor[Screen::Modifiers.index()] = 0;
    }

    /// The knobs the host set through All Players since this was last asked (P134), which online
    /// go to every seat and not only this machine's.
    pub fn take_mods_all(&mut self) -> Vec<Knob> {
        std::mem::take(&mut self.mods_all_set)
    }

    /// The mod packs the Mods page lists: every pack the folder has had while it was read this
    /// session, in the order their tracks came.
    pub fn packs(&self) -> Vec<Pack> {
        let mut out: Vec<Pack> = Vec::new();
        for (id, _) in &self.mods_seen {
            let prefix = pack_of(id);
            match out.iter_mut().find(|p| p.prefix == prefix) {
                Some(p) => p.tracks += 1,
                None => out.push(Pack { prefix: prefix.into(), name: pack_name(prefix), tracks: 1 }),
            }
        }
        out
    }

    /// The music packs the Mods page lists (P122), `(id, name, songs)`: every one the folder has had
    /// while it was read this session, in id order.
    pub fn music_packs(&self) -> &[(String, String, usize)] {
        &self.music_seen
    }

    /// How many of the Mods page's packs are on, of how many: the track packs and the music packs.
    pub fn packs_on(&self) -> (usize, usize) {
        let (packs, music) = (self.packs(), self.music_packs());
        let off = &self.settings.mods_off;
        let on = packs.iter().filter(|p| !off.contains(&p.prefix)).count() + music.iter().filter(|m| !off.contains(&m.0)).count();
        (on, packs.len() + music.len())
    }

    fn mods_rows(&self) -> Vec<Row> {
        let mut rows = vec![Row::on_off(Key::ModsFolder, "Ler a pasta de mods", self.settings.mods, "Desligado, nada é lido de mods/ ao lado do disco e toda escolha é só do disco.")];
        rows.push(Row::new(Key::Store, Kind::Opens, "Explorar a loja", "Pistas, pacotes de manobras e música da loja de mods do openMX, conferidos e instalados na pasta de mods."));
        rows.push(Row::new(Key::Upload, Kind::Opens, "Enviar para a loja", "Compartilhe mods que você fez na loja de mods do openMX, conectado com um token do Hugging Face; e retire os seus."));
        rows.push(Row::heading("Instalados"));
        let packs = self.packs();
        if packs.is_empty() && self.music_seen.is_empty() {
            rows.push(Row::heading("Nada na pasta de mods"));
        }
        for (i, p) in packs.iter().enumerate() {
            let on = !self.settings.mods_off.contains(&p.prefix);
            let tracks = if p.tracks == 1 { "1 pista".to_string() } else { format!("{} pistas", p.tracks) };
            let mut r = Row::on_off(Key::Pack(i), &p.name, on, &format!("{tracks}, listadas em Mods no Free Ride."));
            r.note = Some(format!("{} na pasta", p.prefix));
            rows.push(r.off_if(!self.settings.mods, "A pasta de mods está desligada"));
        }
        // The music packs beside them (P122), each switched by its whole id.
        for (i, (id, name, songs)) in self.music_packs().iter().enumerate() {
            let on = !self.settings.mods_off.contains(id);
            let songs = if *songs == 1 { "1 música".to_string() } else { format!("{songs} músicas") };
            let mut r = Row::on_off(Key::MusicPack(i), name, on, &format!("Pacote de música, {songs}, para o controle Trilhas do usuário."));
            r.note = Some(format!("music/{id} na pasta"));
            rows.push(r.off_if(!self.settings.mods, "A pasta de mods está desligada"));
        }
        rows
    }

    /// The first row the cursor can stop on.
    pub(super) fn first_row(rows: &[Row]) -> usize {
        rows.iter().position(Row::selectable).unwrap_or(0)
    }

    /// Open Settings on a tab, its cursor on the first row.
    pub(super) fn open_settings(&mut self, tab: usize) {
        self.tab[Screen::Settings.index()] = tab.min(SETTINGS_TABS.len() - 1);
        if tab == TAB_AUDIO {
            // The song row starts on the song playing.
            if let Some(i) = self.music_now.as_ref().and_then(|now| self.music_choices.iter().position(|(id, _)| id == now)) {
                self.music_at = i;
            }
        }
        self.push(Screen::Settings);
        self.cursor[Screen::Settings.index()] = Menu::first_row(&self.page_of(Screen::Settings));
    }

    /// Open `screen` (Settings or the Garage) on tab `tab` over the main menu, its cursor on the
    /// first row, for `--screen`'s tab words (P123).
    pub fn open_tab(&mut self, screen: Screen, tab: usize) {
        self.main();
        match screen {
            Screen::Garage => {
                self.open_garage();
                self.tab[Screen::Garage.index()] = tab.min(GARAGE_TABS.len() - 1);
                self.cursor[Screen::Garage.index()] = Menu::first_row(&self.page_of(Screen::Garage));
            }
            _ => self.open_settings(tab),
        }
    }

    /// A press on an option page: Circle leaves, L1 and R1 step the tabs round, up and down walk the
    /// rows over the headings, and left, right and Cross change the row in place.
    pub(super) fn walk_page(&mut self, screen: Screen, p: Press) {
        if self.over.as_ref().is_some_and(|o| o.0 == screen) {
            self.answer_over(p);
            return;
        }
        if self.listing.is_some() {
            self.walk_list(screen, p);
            return;
        }
        if p.back || (screen == Screen::Garage && p.start) {
            match screen {
                Screen::Garage => self.close_garage(),
                _ => self.pop(),
            }
            return;
        }
        let i = screen.index();
        // P341: in the Garage L1 and R1 step the lit machine's livery, from any row of the Machines
        // tab, as the stage's arrows do, and L2 and R2 are its tabs; on every other page L1 and R1
        // are the tabs.
        let garage = screen == Screen::Garage;
        if garage && (p.l1 || p.r1) {
            if self.on_machines() {
                self.step_garage_machine(if p.l1 { -1 } else { 1 });
            }
            return;
        }
        let tabs = self.tabs(screen).len();
        let (back, on) = if garage { (p.l2, p.l2 || p.r2) } else { (p.l1, p.l1 || p.r1) };
        if tabs > 0 && on {
            self.tab[i] = cycle(self.tab[i], if back { -1 } else { 1 }, tabs);
            self.cursor[i] = Menu::first_row(&self.page_of(screen));
            return;
        }
        let rows = self.page_of(screen);
        if rows.is_empty() {
            return;
        }
        let n = rows.len();
        let mut at = self.cursor[i].min(n - 1);
        if !rows[at].selectable() {
            at = Menu::first_row(&rows);
        }
        self.cursor[i] = at;
        // P341: the Machines tab's grid, its tiles in lines.
        if let Some(to) = super::tiles::grid_step(&rows, at, p).filter(|_| garage && self.on_machines()) {
            self.cursor[i] = to;
            return;
        }
        if p.up || p.down {
            let step = if p.up { -1 } else { 1 };
            let mut to = at;
            for _ in 0..n {
                to = cycle(to, step, n);
                if rows[to].selectable() {
                    break;
                }
            }
            self.cursor[i] = to;
            return;
        }
        if !(p.ok || p.left || p.right) || rows[at].off.is_some() {
            return;
        }
        // P277: Cross opens a many-choice row's list on the choice it is on; left and right still
        // step it, unopened.
        if p.ok && rows[at].listed() {
            self.listing = Some((screen, at, rows[at].now.unwrap_or(0)));
            return;
        }
        self.change(&rows[at], p);
    }

    /// Change a row by a press.
    fn change(&mut self, row: &Row, p: Press) {
        self.change_to(row, p, None);
    }

    /// Change a row by a press, or to choice `pick` of a dropdown's (P277).
    fn change_to(&mut self, row: &Row, p: Press, pick: Option<usize>) {
        let side = p.left || p.right;
        let d = by(p);
        let next = |row: &Row| pick.unwrap_or_else(|| cycle(row.now.unwrap_or(0), d, row.choices.len()));
        // the modifiers page's Player row, and whether it is the host's with All Players (P134)
        let mods_players = (self.screen() == Some(Screen::Modifiers)).then(|| self.mods_own().is_none());
        // P387's rows ask the shell, which owns the bike's file
        if self.change_physics(row, p) {
            return;
        }
        // P223: a row the presets set, changed by hand (here or by the Original switch), ends Auto.
        let look = super::video::Look::of(&self.settings);
        let s = &mut self.settings;
        match row.key {
            Key::Heading => return,
            Key::Player if mods_players.is_some() => {
                // All Players at the head of the row, the host's alone (P134).
                if mods_players == Some(true) {
                    let at = if self.mods_all { 0 } else { self.player.min(PLAYERS - 1) + 1 };
                    let to = cycle(at, d, PLAYERS + 1);
                    self.mods_all = to == 0;
                    if to > 0 {
                        self.player = to - 1;
                    }
                }
                return;
            }
            Key::Player => {
                let n = if self.screen() == Some(Screen::Garage) { self.garages.len().clamp(1, PLAYERS) } else { PLAYERS };
                self.player = cycle(self.player, d, n);
                return;
            }
            Key::Wrecks => s.wrecks = !s.wrecks,
            Key::AirWrecks => s.air_wrecks = !s.air_wrecks,
            Key::Vibration => s.vibration = !s.vibration,
            Key::BackwardsBail => s.backwards_bail = !s.backwards_bail,
            Key::PropsPutBack => s.props_put_back = !s.props_put_back,
            Key::Bays => s.bays = !s.bays,
            Key::Tricks => s.tricks = Tricks::ALL[next(row)],
            Key::Handling => {
                let seat = self.garage_seat();
                let (choices, first) = (self.handling_choices(), self.first_handling_pack());
                let Some(g) = self.garages.get_mut(seat) else { return };
                roster::step_handling(&choices, &mut g.pick, roster::BIKE, by(p), first.as_deref());
                return;
            }
            Key::BrakeGyro => s.gyro.brake = !s.gyro.brake,
            Key::GasGyro => s.gyro.gas = !s.gyro.gas,
            Key::TrickPack(i) => {
                let ids = self.trick_pack_ids();
                let Some(id) = ids.get(i).cloned() else { return };
                self.settings.toggle_trick_pack(&id, &ids);
            }
            Key::Modifiers if p.ok => {
                self.open_modifiers();
                return;
            }
            Key::OriginalPage if p.ok => {
                self.open_original();
                return;
            }
            Key::Store if p.ok => {
                self.open_store();
                return;
            }
            Key::Upload if p.ok => {
                self.open_store_upload();
                return;
            }
            Key::Hud => s.overlay = Overlay::CHOICES[next(row)],
            Key::Speedometer => s.speedometer = Speedometer::ALL[next(row)],
            Key::Minimap => s.minimap = !s.minimap,
            // Cross steps it up and round from the top, as a slider does.
            Key::HudScale => s.hud_scale = hud_scale_step(s.hud_scale, p.left, p.right),
            Key::DrawDistance => s.graphics = fog_step(s.graphics, p.left, p.right),
            Key::WorldSky => s.world_sky = WorldSky::ALL[next(row)],
            Key::TextureFiltering => s.filtering = Filtering::ALL[next(row)],
            Key::Shadows => s.shadows = Shadows::ALL[next(row)],
            Key::ShadowQuality => s.shadow_quality = ShadowQuality::ALL[next(row)],
            Key::Updates => s.updates = Updates::ALL[next(row)],
            Key::AspectRatio => s.picture = Picture::ALL[next(row)],
            Key::ButtonIcons => s.button_icons = ButtonIcons::ALL[next(row)],
            Key::RenderScale => s.render_scale = RenderScale::ALL[next(row)],
            Key::VSync => s.vsync = !s.vsync,
            Key::ShowFps => s.show_fps = !s.show_fps,
            Key::Colour16 => s.colour16 = !s.colour16,
            Key::AutoPhoto(k) => {
                let a = &mut s.auto_photos;
                if let Some(on) = [&mut a.wrecks, &mut a.tricks, &mut a.results].into_iter().nth(k) {
                    *on = !*on;
                }
            }
            Key::FrameLimit => s.frame_limit = pick.and_then(|j| FrameLimit::ALL.get(j).copied()).unwrap_or_else(|| s.frame_limit.step(p.left)),
            Key::VideoPreset if pick.is_some() => {
                let j = pick.unwrap_or(0);
                if j + 1 >= row.choices.len() {
                    return;
                }
                super::video::set_row(s, j);
            }
            Key::VideoPreset => {
                // Custom is shown, never stepped onto: past it is Auto again.
                let (n, from) = (row.choices.len() - 1, row.now.unwrap_or(0));
                let to = match from >= n {
                    true if d < 0 => n - 1,
                    true => 0,
                    false => cycle(from, d, n),
                };
                super::video::set_row(s, to);
            }

            Key::Detail => s.detail = super::video::Detail::ALL[next(row)],
            Key::Mix => s.set_mix(Mix::ALL[next(row)]),
            // Cross steps a slider up and round from the top, as the original's page does.
            Key::Level(i) => s.nudge(i, p.left, p.right),
            Key::MusicPlays if pick.is_some() => {
                if !self.play_choice(pick.unwrap_or(0)) {
                    return;
                }
            }
            Key::MusicPlays => self.music_plays(d),
            Key::Song if pick.is_some() => self.pick_song(pick.unwrap_or(0)),
            Key::Song if side => self.step_song(d),
            Key::SkipSong if p.ok => {
                self.music_held = false;
                self.skip_song();
            }
            Key::BackSong if p.ok => {
                self.work_deck(Deck::Back);
            }
            Key::HoldMusic if p.ok => {
                self.work_deck(Deck::Hold);
            }
            Key::BikeLayout => {
                let i = self.control_seat();
                let (layout, preset) = control_choices()[next(row)];
                self.controls.layouts[i] = layout;
                self.controls.presets[i] = preset;
            }
            Key::Keyboard => self.controls.home_row_keys = !self.controls.home_row_keys,
            Key::PlaneLayout => {
                let i = self.control_seat();
                self.controls.planes[i] = Layout::ALL[next(row)];
            }
            Key::Markers => {
                let i = self.control_seat().min(SEATS_MAX - 1);
                self.settings.markers[i] = next(row) == 0;
            }
            Key::PreloadAxis => {
                let i = self.control_seat().min(SEATS_MAX - 1);
                self.settings.preload_axes[i] = PreloadAxis::ALL[next(row).min(PreloadAxis::ALL.len() - 1)];
            }
            Key::Sticks => {
                let i = self.control_seat().min(SEATS_MAX - 1);
                self.settings.dual_sticks[i] = next(row) == 1;
            }
            Key::DeadZone => {
                let ring = dead_zone_ring();
                let to = ring[next(row).min(ring.len() - 1)];
                match self.dead_zone_seat() {
                    Some(seat) => self.settings.modifiers.set(seat, Knob::StickDeadZone, to),
                    None => (0..SEATS_MAX).for_each(|seat| self.settings.modifiers.set(seat, Knob::StickDeadZone, to)),
                }
            }
            Key::Nintendo => self.controls.nintendo_positions = !self.controls.nintendo_positions,
            Key::Controller => {
                // First Found keeps the named device to come back to.
                match self.controls.pad.take() {
                    Some(d) => self.pad_kept = Some(d),
                    None => self.controls.pad = self.pad_kept.clone(),
                }
            }
            Key::Pressure => {
                if self.controls.pressure.is_empty() {
                    self.controls.pressure = self.pressure_kept.clone().unwrap_or_default();
                } else {
                    self.pressure_kept = Some(std::mem::take(&mut self.controls.pressure));
                }
            }
            Key::Camera(i) => {
                let seat = self.player.min(SEATS_MAX - 1);
                // Cross puts the slider back to the original's.
                self.settings.cameras[seat].step(i, p.left, p.right);
            }
            Key::CameraDefault | Key::CameraOriginal if p.ok => {
                let to = if row.key == Key::CameraDefault { CameraView::DEFAULT } else { CameraView::ORIGINAL };
                let seat = self.camera_seat();
                self.settings.cameras[seat] = to;
                // Every preset's: the disc presets' own numbers go too (P163).
                self.settings.camera_sets[seat].clear_disc_looks();
                // And the first-person sliders (P389), whose default is the disc's too.
                self.settings.fp_adjust[seat] = FpTrim::ORIGINAL;
            }
            Key::CameraPreset => {
                match pick {
                    Some(j) => self.camera_pick = j,
                    None => self.step_camera_pick(d),
                }
                return;
            }
            Key::CameraOwn(i) => {
                let Some(pick) = self.camera_picked() else { return };
                self.step_camera_look(&pick, i, p.left, p.right);
            }
            Key::CameraFollow if p.ok => {
                let Some(pick) = self.camera_picked() else { return };
                let seat = self.camera_seat();
                self.settings.camera_sets[seat].remove(pick.machine, &pick.name);
            }
            // P246: asked first, on Cancel.
            Key::CameraDelete if p.ok => {
                let (Some(page), Some(pick)) = (self.screen(), self.camera_picked()) else { return };
                self.over = Some((page, super::Over::DeleteCamera(pick), 1));
                return;
            }
            Key::CameraSave if p.ok => {
                self.type_for(Typing::Camera);
                return;
            }
            Key::CameraSaveOver => {
                let overs = self.camera_over_choices();
                let n = overs.len();
                if side {
                    self.camera_over = cycle(self.camera_over, d, n);
                    return;
                }
                let (Some(page), Some(over)) = (self.screen(), overs.get(self.camera_over.min(n.saturating_sub(1)))) else { return };
                self.over = Some((page, super::Over::Camera(over.clone()), 1));
                return;
            }
            Key::CameraCycle => {
                let seat = self.camera_seat();
                self.settings.camera_sets[seat].cycle = cameras::Cycle::ALL[next(row)];
            }
            Key::FirstPerson(i) => {
                let seat = self.camera_seat();
                // Cross puts the slider back to the original's.
                self.settings.fp_adjust[seat].step(i, p.left, p.right);
            }
            Key::Garage(g) => {
                self.change_garage(g, p);
                return;
            }
            // P341: a tile's Cross; its left and right walk the grid.
            Key::Tile(_) => {
                self.take_tile();
                return;
            }
            Key::ModsMachine => {
                let all = self.mods_categories();
                self.mods_category = all[next(row).min(all.len() - 1)];
                return;
            }
            Key::Knob(knob) => {
                // From Mixed a step goes from 1P's.
                let now = self.knob_value(knob).unwrap_or_else(|| self.settings.modifiers.get(0, knob));
                let to = match (p.left, p.right) {
                    (true, _) => knob.step(now, false),
                    (_, true) => knob.step(now, true),
                    // Cross puts the one modifier back.
                    _ => game_sim::modifiers::ORIGINAL,
                };
                self.set_knob(knob, to);
            }
            Key::LoadPreset => {
                let n = self.settings.presets.len();
                if side {
                    self.mod_preset = cycle(self.mod_preset, d, n);
                    return;
                }
                let preset = self.settings.presets[self.mod_preset.min(n - 1)].1;
                self.load_mods(&preset);
            }
            Key::SavePreset if p.ok => {
                self.type_for(Typing::Preset);
                return;
            }
            Key::SaveOverPreset if p.ok => {
                let (Some(page), n) = (self.screen(), self.settings.presets.len()) else { return };
                self.over = Some((page, super::Over::Mods(self.mod_preset.min(n - 1)), 1));
                return;
            }
            // P246: asked first, on Cancel.
            Key::DeletePreset if p.ok => {
                let (Some(page), n) = (self.screen(), self.settings.presets.len()) else { return };
                self.over = Some((page, super::Over::DeleteMods(self.mod_preset.min(n - 1)), 1));
                return;
            }
            Key::ResetMods if p.ok => {
                self.load_mods(&Mods::original());
                // The host's All Players reset is the whole ride's: the world's wrecks back on too.
                if self.mods_seat().is_none() {
                    self.settings.wrecks = true;
                    self.settings.props_put_back = false;
                    if self.air_held().is_none() {
                        self.settings.air_wrecks = true;
                        self.settings.backwards_bail = false;
                    }
                }
            }
            Key::ModsFolder => s.mods = !s.mods,
            // From Mixed, a press is On first.
            Key::Original => self.set_original(next(row) == 1 || row.now.is_none()),
            Key::Departure(dep) => self.set_departure(dep, next(row) == 1 || row.now.is_none()),
            Key::Pack(i) => {
                let Some(pack) = self.packs().get(i).map(|p| p.prefix.clone()) else { return };
                match self.settings.mods_off.iter().position(|p| *p == pack) {
                    Some(at) => {
                        self.settings.mods_off.remove(at);
                    }
                    None => self.settings.mods_off.push(pack),
                }
                self.cursor[Screen::Tracks.index()] = self.track_index();
            }
            Key::MusicGame(i) => {
                let Some(g) = self.music_games.get(i).cloned() else { return };
                let off = if g.pack { &mut self.settings.mods_off } else { &mut self.settings.music_off };
                match off.iter().position(|k| *k == g.key) {
                    Some(at) => {
                        off.remove(at);
                    }
                    None => off.push(g.key),
                }
            }
            Key::MusicPack(i) => {
                let Some(id) = self.music_packs().get(i).map(|p| p.0.clone()) else { return };
                match self.settings.mods_off.iter().position(|p| *p == id) {
                    Some(at) => {
                        self.settings.mods_off.remove(at);
                    }
                    None => self.settings.mods_off.push(id),
                }
            }
            _ => return,
        }
        if row.key != Key::VideoPreset && super::video::Look::of(&self.settings) != look {
            self.settings.video_auto = false;
        }
        self.changed = true;
    }

    /// Music Plays stepped: One Song repeats the song playing, or the song row's, and is passed over
    /// with no songs at all.
    fn music_plays(&mut self, d: i32) {
        let one = self.music_now.clone().or_else(|| self.song_at().map(str::to_string));
        let mut at = self.plays();
        loop {
            at = cycle(at, d, PLAYS.len());
            if at != PLAYS_ONE || one.is_some() {
                break;
            }
        }
        self.play_choice(at);
    }

    /// Music Plays set to its choice `at` (P277's pick, and a step's): whether it could be, One Song
    /// needing a song to repeat.
    fn play_choice(&mut self, at: usize) -> bool {
        let one = self.music_now.clone().or_else(|| self.song_at().map(str::to_string));
        if at == PLAYS_ONE && one.is_none() {
            return false;
        }
        self.settings.music = match at {
            0 => "shuffle".into(),
            1 => "order".into(),
            3 => "off".into(),
            _ => {
                let id = one.unwrap_or_default();
                if let Some(i) = self.music_choices.iter().position(|(c, _)| *c == id) {
                    self.music_at = i;
                }
                self.tunes.push(Tune::Play(id.clone()));
                id
            }
        };
        true
    }

    /// The Song row's song `i` picked from its list (P277): the one repeated, and it plays.
    fn pick_song(&mut self, i: usize) {
        let Some((id, _)) = self.music_choices.get(i) else { return };
        let id = id.clone();
        self.music_at = i;
        self.settings.music = id.clone();
        self.tunes.push(Tune::Play(id));
    }

    /// The Song row stepped: the next song is the one repeated, and plays.
    fn step_song(&mut self, d: i32) {
        let n = self.music_choices.len();
        if n == 0 {
            return;
        }
        let i = self.music_choices.iter().position(|(id, _)| *id == self.settings.music).unwrap_or(self.music_at);
        self.music_at = cycle(i, d, n);
        let id = self.music_choices[self.music_at].0.clone();
        self.settings.music = id.clone();
        self.tunes.push(Tune::Play(id));
    }

    /// Skip Song: on to the next song, which under One Song is the next one repeated.
    pub(super) fn skip_song(&mut self) {
        if self.plays() == PLAYS_ONE {
            self.step_song(1);
        } else {
            self.tunes.push(Tune::Skip);
        }
    }

    /// Back a song (P174): the one played before, which under One Song is the one before in the
    /// list, repeated. The music plays on if it was held.
    pub(super) fn back_song(&mut self) {
        self.music_held = false;
        if self.plays() == PLAYS_ONE {
            self.step_song(-1);
        } else {
            self.tunes.push(Tune::Back);
        }
    }

    /// A Garage row changed: left and right turn it, Cross types the name or number, or saves the
    /// look.
    fn change_garage(&mut self, row: roster::Row, p: Press) {
        let seat = self.garage_seat();
        let Some(at) = roster::ROWS.iter().position(|r| *r == row) else { return };
        let side = p.left || p.right;
        match row {
            roster::Row::Name if p.ok => self.type_for(Typing::Name),
            roster::Row::Name => {}
            roster::Row::Number if p.ok => self.type_for(Typing::Number),
            roster::Row::Number => {
                let Some(g) = self.garages.get_mut(seat) else { return };
                let n: i32 = g.pick.look.number.parse().unwrap_or(0);
                g.pick.look.number = (cycle(n.max(1) as usize - 1, by(p), 999) + 1).to_string();
            }
            roster::Row::Preset => {
                let Some(g) = self.garages.get_mut(seat) else { return };
                g.row = at;
                if side {
                    g.turn_preset(&self.catalogue, &self.looks, by(p));
                } else if g.cross(&mut self.looks) == roster::Cross::Saved {
                    self.looks_changed = true;
                }
            }
            _ => {
                let Some(g) = self.garages.get_mut(seat) else { return };
                g.row = at;
                g.turn(&self.catalogue, by(p));
            }
        }
    }
}

impl Departure {
    /// The Settings tab its switch is on (P128): the graphics ones are on Graphics, the rest under
    /// the Original Game page's master switch, which the Ride tab opens (P179).
    pub fn tab(self) -> usize {
        match self {
            Departure::Fog | Departure::Foliage | Departure::Textures | Departure::Filtering | Departure::Shadows => TAB_GRAPHICS,
            // P176: Aspect Ratio, on Display.
            Departure::Picture => TAB_DISPLAY,
            Departure::Controls | Departure::Cameras | Departure::Markers => TAB_RIDE,
        }
    }

    /// The key of its switch's row: the fog's is Draw Distance (V32), the same setting.
    pub fn key(self) -> Key {
        match self {
            Departure::Fog => Key::DrawDistance,
            Departure::Filtering => Key::TextureFiltering,
            Departure::Shadows => Key::ShadowQuality,
            Departure::Picture => Key::AspectRatio,
            d => Key::Departure(d),
        }
    }
}

/// The Fog slider's names for its steps (P276): how many times the original's.
pub fn graphics_label(g: Graphics) -> &'static str {
    match g {
        Graphics::Full => "Mapa inteiro",
        Graphics::Original => "Original",
        Graphics::Far => "4x",
        Graphics::Farther => "8x",
        Graphics::Times(2) => "2x",
        Graphics::Times(3) => "3x",
        Graphics::Times(6) => "6x",
        Graphics::Times(12) => "12x",
        Graphics::Times(16) => "16x",
        Graphics::Times(_) => "Personalizado",
    }
}

/// The Fog slider a step nearer or further (P276) — or, with neither, a step further and round from
/// the whole map to the original's, as Cross steps a slider. A value off the slider starts from
/// its nearest step at or below it.
pub fn fog_step(g: Graphics, nearer: bool, further: bool) -> Graphics {
    let steps = Graphics::SLIDER;
    let k = g.multiple().unwrap_or(f32::INFINITY);
    let at = steps.iter().rposition(|s| s.multiple().unwrap_or(f32::INFINITY) <= k).unwrap_or(0);
    let last = steps.len() - 1;
    steps[match (nearer, further) {
        (true, _) => at.saturating_sub(1),
        (_, true) => (at + 1).min(last),
        _ if at >= last => 0,
        _ => at + 1,
    }]
}

/// `n` with a comma every three digits.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
