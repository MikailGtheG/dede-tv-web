//! Interface texts in German, Turkish and English.
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    De,
    Tr,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::Tr => "tr",
            Lang::En => "en",
        }
    }

    /// The language's own name, shown in the language list.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::De => "Deutsch",
            Lang::Tr => "Türkçe",
            Lang::En => "English",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "de" => Some(Lang::De),
            "tr" => Some(Lang::Tr),
            "en" => Some(Lang::En),
            _ => None,
        }
    }

    /// `LANGUAGE=de|tr|en` in the UI configuration; German otherwise.
    pub fn from_config(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| {
                text.lines()
                    .filter_map(|line| line.trim().strip_prefix("LANGUAGE="))
                    .next_back()
                    .and_then(|value| Lang::parse(value.trim()))
            })
            .unwrap_or(Lang::De)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Text {
    AppName,
    SetupTitle,
    SetupIntro,
    SetupCode,
    NewPassword,
    RepeatPassword,
    PasswordHint,
    Save,
    LoginTitle,
    Password,
    LogIn,
    LogOut,
    HomeTitle,
    HomeIntro,
    WrongCode,
    CodeExpired,
    WrongPassword,
    PasswordTooShort,
    PasswordTooLong,
    PasswordMismatch,
    TooManyAttempts,
    RequestRejected,
    SavingFailed,
    PasswordSaved,
    ChannelsTitle,
    ChannelsIntro,
    NoChannels,
    NewChannel,
    ChannelName,
    ChannelNumber,
    NumberHint,
    Create,
    Films,
    NoFilms,
    UploadFilms,
    UploadHint,
    Upload,
    Delete,
    DeleteChannel,
    DeleteChannelHint,
    SendToTv,
    SendToTvHint,
    Applying,
    ApplyingHint,
    Applied,
    ApplyFailed,
    Back,
    NameInvalid,
    NumberInvalid,
    NumberTaken,
    TooManyChannels,
    UploadDone,
    UploadBadName,
    UploadExists,
    UploadFailed,
    UploadNeedsInstall,
    ConfigUnreadable,
    FilmDeleted,
    FolderFailed,
    LanguageTitle,
    LanguageIntro,
    TimezoneTitle,
    AdsTitle,
    AdsIntro,
    AdsInterval,
    AdsChannels,
    AdsSpots,
    AdsPriority,
    AdsPriorityHint,
    AdsNone,
    AdsUpload,
    AdsDrop,
    AdsUploadHint,
    AdsDeleted,
    AdsInvalid,
    TimezoneIntro,
    TimezoneNow,
    IptvTitle,
    IptvIntro,
    IptvCurrent,
    IptvNone,
    IptvM3u,
    IptvEpg,
    IptvInvalid,
    RemoteTitle,
    RemoteIntro,
    RemoteHome,
    RemoteAway,
    WgDevices,
    WgNone,
    WgAddTitle,
    WgName,
    WgEndpoint,
    WgRouterHint,
    WgAdd,
    WgRemove,
    WgInvalid,
    WgPeerTitle,
    WgPeerHint,
    WgPeerDone,
    WgPeerReady,
    TsIntro,
    TsOff,
    TsWaiting,
    TsOn,
    TsConnect,
    TsCheck,
    TsDisconnect,
    TsLoginTitle,
    TsLoginHint,
    TsOpen,
    SystemTitle,
    SystemIntro,
    RestartTv,
    RestartTvHint,
    Reboot,
    RebootHint,
    DiagTitle,
    DiagHint,
    DiagRun,
    MeasureTitle,
    LineupTitle,
    StatsTitle,
    MediaCompress,
    MediaSaved,
    MediaPending,
    MediaWarning,
    MediaTitle,
    MediaHint,
    MediaGpu,
    MediaCpu,
    MediaReady,
    MediaNow,
    MediaPaused,
    MediaFailed,
    StatsIntro,
    StatsEmpty,
    StatsChannel,
    Stats24h,
    Stats7d,
    Stats30d,
    StatsAll,
    StatsUnit,
    StatsDownload,
    PrayerTitle,
    PrayerIntro,
    PrayerPlace,
    PrayerNoPlace,
    PrayerPlaceNumber,
    PrayerUntil,
    PrayerNoTimes,
    PrayerId,
    PrayerIdHint,
    PrayerEzanAt,
    PrayerChoose,
    PrayerCountry,
    PrayerState,
    PrayerDistrict,
    PrayerNext,
    PrayerTake,
    PrayerListMissing,
    PrayerFile,
    PrayerEzanStored,
    PrayerEzanMissing,
    PrayerUpload,
    PrayerTest,
    PrayerTestPlayed,
    PrayerEzanSaved,
    PrayerEzanBad,
    PrayerPlaceInvalid,
    CamTitle,
    CamIntro,
    CamDeleteHint,
    CamEnabled,
    CamNextcloud,
    CamUrl,
    CamUser,
    CamAppPassword,
    CamFolder,
    CamKeep,
    CamName,
    CamHost,
    CamPassword,
    CamRowHint,
    CamInvalid,
    CamStatus,
    CamNoStatus,
    CamCard,
    CamBuffer,
    CamWaiting,
    CamErrSd,
    CamErrCamera,
    CamErrFetch,
    CamErrUpload,
    CamErrDelete,
    CamFull,
    CamRecordings,
    CamNoRecordings,
    CamAsked,
    CamFetch,
    CamFetchHint,
    CamDate,
    CamFrom,
    CamMinutes,
    CamFetchQueued,
    CamFetchInvalid,
    LineupIntro,
    LineupEmpty,
    LineupInternet,
    LineupOwn,
    LineupBlocked,
    LineupDead,
    LineupRelease,
    LineupBlock,
    LineupUnblock,
    LineupSave,
    LineupUnsaved,
    LineupHint,
    LineupChanged,
    MeasureHint,
    MeasureRun,
    MeasureDownload,
    DiagUptime,
    DiagHours,
    DiagMinutes,
    DiagMedia,
    DiagFreeOf,
    DiagSystem,
    DiagFailed,
    DiagNone,
    UnitTv,
    UnitGuard,
    UnitConsole,
    StateActive,
    StateInactive,
    StateFailed,
    StateOther,
    DiagDone,
    UpdTitle,
    UpdIntro,
    UpdCurrent,
    UpdAvailable,
    UpdUpToDate,
    UpdChecking,
    UpdDownloading,
    UpdRestarting,
    UpdFailed,
    UpdErrUnreachable,
    UpdErrBadImage,
    UpdErrNoSpace,
    UpdErrNoPartition,
    UpdErrDidNotStart,
    UpdErrOther,
    UpdErrNeedsUefi,
    DiagVersion,
    DiagStartedFrom,
    DiagFromCd,
    DiagFromDisk,
    DiagKept,
    Yes,
    No,
    DiagFilms,
    DiagSeconds,
    DiagLog,
    DiagLogHint,
    InstTitle,
    InstIntro,
    InstChoose,
    InstNone,
    InstConfirm,
    InstStart,
    InstNeedConfirm,
    V6Title,
    V6Intro,
    V6Address,
    V6NoAddress,
    V6Router,
    V6Name,
    V6NameHint,
    V6NameInvalid,
    V6GuideTitle,
    V6Vf1,
    V6Vf2,
    V6Vf3,
    V6Vf4,
    V6VfWarn,
    V6Fb1,
    V6Fb2,
    V6Fb3,
    V6Fb4,
    V6DynTitle,
    V6DynHint,
    V6DynUrl,
    V6DynStatus,
    V6DynOk,
    V6DynFailed,
    V6DynNoIpv6,
    V6DynPending,
    V6DynOff,
    V6UrlInvalid,
    V6Link,
    CtlTitle,
    CtlIntro,
    CtlVolumeTitle,
    CtlVolumeHint,
    CtlStart,
    CtlMax,
    CtlSave,
    CtlVolumeInvalid,
    CtlKeysTitle,
    CtlLearnHint,
    CtlLearn,
    CtlClear,
    CtlClearAll,
    CtlNone,
    CtlRemote,
    CtlLearned,
    CtlNoKey,
    CtlVolUp,
    CtlVolDown,
    CtlMute,
    CtlChUp,
    CtlChDown,
    CtlUp,
    CtlDown,
    CtlLeft,
    CtlRight,
    CtlOk,
    CtlBack,
    CtlDigit,
    InstCopying,
    InstPartitioning,
    InstDone,
    InstFailed,
    InstErrSmall,
    InstErrInUse,
    InstErrSource,
    UpdLastCheck,
    UpdCheck,
    UpdInstall,
    UpdInstallHint,
    TvTitle,
    TvIntro,
    TvPicture,
    TvPaused,
    TvOffline,
    TvVolume,
    TvChannel,
    TvKeys,
    OrderSaved,
    FilmsInOrder,
    MoveUp,
    MoveDown,
    DropTitle,
    DropOr,
    PickFolder,
    FreeSpace,
    Of,
    UploadWaiting,
    UploadDoneOne,
    UploadSkipped,
    UploadAllDone,
    EditChannel,
    FilmCount,
    BackupTitle,
    BackupHint,
    BackupWithFilms,
    BackupDownload,
    RestoreTitle,
    RestoreHint,
    RestoreUpload,
    RestoreBad,
    RestorePreview,
    RestoreReplaces,
    RestoreApply,
    RestoreCancel,
    RestoreLanguage,
    RestoreChannels,
    RestoreIptv,
    RestoreKeys,
    RestoreVolume,
    RestoreRouter,
    RestoreNone,
    RestoreNeedsInstall,
    DevTitle,
    DevHint,
    DevPassword,
    DevOn,
    DevOff,
    DevActive,
    DevSsh,
    DevKeyTitle,
    DevKeyHint,
    DevKeyDownload,
    DevKeyGone,
    DevOnDone,
    AudioTitle,
    AudioHint,
    AudioAuto,
    AudioInternal,
    AudioTv,
    AudioOutput,
    AudioNotConnected,
    AudioTest,
    AudioTestPlayed,
}

pub fn t(lang: Lang, text: Text) -> &'static str {
    use Text::*;
    match (lang, text) {
        (_, AppName) => "Dede TV",

        (Lang::De, SetupTitle) => "Einrichtung",
        (Lang::Tr, SetupTitle) => "Kurulum",
        (Lang::En, SetupTitle) => "Setup",

        (Lang::De, SetupIntro) => "Der Fernseher zeigt einen achtstelligen Einrichtungscode. Geben Sie ihn hier ein und legen Sie ein Passwort für die Verwaltung fest.",
        (Lang::Tr, SetupIntro) => "Televizyon sekiz haneli bir kurulum kodu gösteriyor. Kodu buraya girin ve yönetim için bir şifre belirleyin.",
        (Lang::En, SetupIntro) => "The TV shows an eight-digit setup code. Enter it here and choose a password for the administration.",

        (Lang::De, SetupCode) => "Einrichtungscode vom Fernseher",
        (Lang::Tr, SetupCode) => "Televizyondaki kurulum kodu",
        (Lang::En, SetupCode) => "Setup code from the TV",

        (Lang::De, NewPassword) => "Neues Passwort",
        (Lang::Tr, NewPassword) => "Yeni şifre",
        (Lang::En, NewPassword) => "New password",

        (Lang::De, RepeatPassword) => "Passwort wiederholen",
        (Lang::Tr, RepeatPassword) => "Şifreyi tekrarlayın",
        (Lang::En, RepeatPassword) => "Repeat password",

        (Lang::De, PasswordHint) => "Mindestens 10 Zeichen.",
        (Lang::Tr, PasswordHint) => "En az 10 karakter.",
        (Lang::En, PasswordHint) => "At least 10 characters.",

        (Lang::De, Save) => "Speichern",
        (Lang::Tr, Save) => "Kaydet",
        (Lang::En, Save) => "Save",

        (Lang::De, LoginTitle) => "Anmelden",
        (Lang::Tr, LoginTitle) => "Giriş",
        (Lang::En, LoginTitle) => "Sign in",

        (Lang::De, Password) => "Passwort",
        (Lang::Tr, Password) => "Şifre",
        (Lang::En, Password) => "Password",

        (Lang::De, LogIn) => "Anmelden",
        (Lang::Tr, LogIn) => "Giriş yap",
        (Lang::En, LogIn) => "Sign in",

        (Lang::De, LogOut) => "Abmelden",
        (Lang::Tr, LogOut) => "Çıkış",
        (Lang::En, LogOut) => "Sign out",

        (Lang::De, HomeTitle) => "Verwaltung",
        (Lang::Tr, HomeTitle) => "Yönetim",
        (Lang::En, HomeTitle) => "Administration",

        (Lang::De, HomeIntro) => "Sie sind angemeldet. Hier verwalten Sie Sender, eigene Filme, Sprache und Fernzugriff.",
        (Lang::Tr, HomeIntro) => "Giriş yaptınız. Buradan kanalları, kendi filmlerinizi, dili ve uzaktan erişimi yönetebilirsiniz.",
        (Lang::En, HomeIntro) => "You are signed in. Manage channels, your own films, language and remote access here.",

        (Lang::De, WrongCode) => "Der Code stimmt nicht. Bitte prüfen Sie die Ziffern auf dem Fernseher.",
        (Lang::Tr, WrongCode) => "Kod yanlış. Lütfen televizyondaki rakamları kontrol edin.",
        (Lang::En, WrongCode) => "The code is wrong. Please check the digits on the TV.",

        (Lang::De, CodeExpired) => "Der Code ist abgelaufen. Der Fernseher zeigt jetzt einen neuen Code.",
        (Lang::Tr, CodeExpired) => "Kodun süresi doldu. Televizyon şimdi yeni bir kod gösteriyor.",
        (Lang::En, CodeExpired) => "The code has expired. The TV now shows a new code.",

        (Lang::De, WrongPassword) => "Das Passwort stimmt nicht.",
        (Lang::Tr, WrongPassword) => "Şifre yanlış.",
        (Lang::En, WrongPassword) => "The password is wrong.",

        (Lang::De, PasswordTooShort) => "Das Passwort ist zu kurz (mindestens 10 Zeichen).",
        (Lang::Tr, PasswordTooShort) => "Şifre çok kısa (en az 10 karakter).",
        (Lang::En, PasswordTooShort) => "The password is too short (at least 10 characters).",

        (Lang::De, PasswordTooLong) => "Das Passwort ist zu lang.",
        (Lang::Tr, PasswordTooLong) => "Şifre çok uzun.",
        (Lang::En, PasswordTooLong) => "The password is too long.",

        (Lang::De, PasswordMismatch) => "Die beiden Passwörter sind nicht gleich.",
        (Lang::Tr, PasswordMismatch) => "İki şifre aynı değil.",
        (Lang::En, PasswordMismatch) => "The two passwords do not match.",

        (Lang::De, TooManyAttempts) => "Zu viele Versuche. Bitte warten Sie 15 Minuten.",
        (Lang::Tr, TooManyAttempts) => "Çok fazla deneme. Lütfen 15 dakika bekleyin.",
        (Lang::En, TooManyAttempts) => "Too many attempts. Please wait 15 minutes.",

        (Lang::De, RequestRejected) => "Die Anfrage wurde abgelehnt. Bitte laden Sie die Seite neu.",
        (Lang::Tr, RequestRejected) => "İstek reddedildi. Lütfen sayfayı yeniden yükleyin.",
        (Lang::En, RequestRejected) => "The request was rejected. Please reload the page.",

        (Lang::De, SavingFailed) => "Speichern fehlgeschlagen. Bitte versuchen Sie es erneut.",
        (Lang::Tr, SavingFailed) => "Kaydetme başarısız. Lütfen tekrar deneyin.",
        (Lang::En, SavingFailed) => "Saving failed. Please try again.",

        (Lang::De, PasswordSaved) => "Das Passwort ist gespeichert.",
        (Lang::Tr, PasswordSaved) => "Şifre kaydedildi.",
        (Lang::En, PasswordSaved) => "The password has been saved.",

        (Lang::De, ChannelsTitle) => "Eigene Sender",
        (Lang::Tr, ChannelsTitle) => "Kendi kanallarım",
        (Lang::En, ChannelsTitle) => "Own channels",

        (Lang::De, ChannelsIntro) => "Ein eigener Sender spielt die Filme aus seinem Ordner rund um die Uhr ab, wie ein Fernsehsender.",
        (Lang::Tr, ChannelsIntro) => "Kendi kanalınız, klasöründeki filmleri bir televizyon kanalı gibi günün her saatinde oynatır.",
        (Lang::En, ChannelsIntro) => "An own channel plays the films in its folder around the clock, like a TV channel.",

        (Lang::De, NoChannels) => "Noch keine eigenen Sender.",
        (Lang::Tr, NoChannels) => "Henüz kendi kanalınız yok.",
        (Lang::En, NoChannels) => "No own channels yet.",

        (Lang::De, NewChannel) => "Neuer Sender",
        (Lang::Tr, NewChannel) => "Yeni kanal",
        (Lang::En, NewChannel) => "New channel",

        (Lang::De, ChannelName) => "Name des Senders",
        (Lang::Tr, ChannelName) => "Kanal adı",
        (Lang::En, ChannelName) => "Channel name",

        (Lang::De, ChannelNumber) => "Sendernummer",
        (Lang::Tr, ChannelNumber) => "Kanal numarası",
        (Lang::En, ChannelNumber) => "Channel number",

        (Lang::De, NumberHint) => "Unter dieser Nummer wählen Sie den Sender auf der Fernbedienung.",
        (Lang::Tr, NumberHint) => "Kanalı kumandada bu numarayla seçersiniz.",
        (Lang::En, NumberHint) => "You select the channel with this number on the remote.",

        (Lang::De, Create) => "Sender anlegen",
        (Lang::Tr, Create) => "Kanalı oluştur",
        (Lang::En, Create) => "Create channel",

        (Lang::De, Films) => "Filme",
        (Lang::Tr, Films) => "Filmler",
        (Lang::En, Films) => "Films",

        (Lang::De, NoFilms) => "Noch keine Filme. Laden Sie unten Filme hoch.",
        (Lang::Tr, NoFilms) => "Henüz film yok. Aşağıdan film yükleyin.",
        (Lang::En, NoFilms) => "No films yet. Upload films below.",

        (Lang::De, UploadFilms) => "Filme hochladen",
        (Lang::Tr, UploadFilms) => "Film yükle",
        (Lang::En, UploadFilms) => "Upload films",

        (Lang::De, UploadHint) => "Videodateien wie MP4 oder MKV. Große Dateien brauchen einige Minuten, bitte die Seite so lange offen lassen.",
        (Lang::Tr, UploadHint) => "MP4 veya MKV gibi video dosyaları. Büyük dosyalar birkaç dakika sürer, lütfen sayfayı bu süre açık bırakın.",
        (Lang::En, UploadHint) => "Video files such as MP4 or MKV. Large files take a few minutes; please keep the page open.",

        (Lang::De, Upload) => "Hochladen",
        (Lang::Tr, Upload) => "Yükle",
        (Lang::En, Upload) => "Upload",

        (Lang::De, Delete) => "Löschen",
        (Lang::Tr, Delete) => "Sil",
        (Lang::En, Delete) => "Delete",

        (Lang::De, DeleteChannel) => "Sender löschen",
        (Lang::Tr, DeleteChannel) => "Kanalı sil",
        (Lang::En, DeleteChannel) => "Delete channel",

        (Lang::De, DeleteChannelHint) => "Die Filme bleiben im Ordner erhalten.",
        (Lang::Tr, DeleteChannelHint) => "Filmler klasörde kalır.",
        (Lang::En, DeleteChannelHint) => "The films stay in the folder.",

        (Lang::De, SendToTv) => "Auf den Fernseher bringen",
        (Lang::Tr, SendToTv) => "Televizyona aktar",
        (Lang::En, SendToTv) => "Send to the TV",

        (Lang::De, SendToTvHint) => "Neue oder gelöschte Filme erscheinen erst nach diesem Schritt. Der Fernseher startet dafür kurz neu.",
        (Lang::Tr, SendToTvHint) => "Yeni veya silinen filmler ancak bu adımdan sonra görünür. Televizyon bunun için kısa süre yeniden başlar.",
        (Lang::En, SendToTvHint) => "New or deleted films appear only after this step. The TV restarts briefly for it.",

        (Lang::De, Applying) => "Wird übernommen …",
        (Lang::Tr, Applying) => "Aktarılıyor …",
        (Lang::En, Applying) => "Applying …",

        (Lang::De, ApplyingHint) => "Der Fernseher startet gleich kurz neu. Diese Seite aktualisiert sich selbst.",
        (Lang::Tr, ApplyingHint) => "Televizyon birazdan kısa süre yeniden başlar. Bu sayfa kendini yeniler.",
        (Lang::En, ApplyingHint) => "The TV will restart briefly. This page refreshes itself.",

        (Lang::De, Applied) => "Fertig. Der Fernseher zeigt die Änderung in etwa einer Minute.",
        (Lang::Tr, Applied) => "Tamam. Televizyon değişikliği yaklaşık bir dakika içinde gösterir.",
        (Lang::En, Applied) => "Done. The TV shows the change in about a minute.",

        (Lang::De, ApplyFailed) => "Übernahme fehlgeschlagen. Fehlercode:",
        (Lang::Tr, ApplyFailed) => "Aktarma başarısız. Hata kodu:",
        (Lang::En, ApplyFailed) => "Applying failed. Error code:",

        (Lang::De, Back) => "Zurück",
        (Lang::Tr, Back) => "Geri",
        (Lang::En, Back) => "Back",

        (Lang::De, NameInvalid) => "Bitte einen neuen Namen ohne Zeichen wie , \" [ ] wählen.",
        (Lang::Tr, NameInvalid) => "Lütfen , \" [ ] gibi karakterler içermeyen yeni bir ad seçin.",
        (Lang::En, NameInvalid) => "Please choose a new name without characters such as , \" [ ].",

        (Lang::De, NumberInvalid) => "Bitte eine Nummer von 1 bis 9999 eingeben.",
        (Lang::Tr, NumberInvalid) => "Lütfen 1 ile 9999 arasında bir numara girin.",
        (Lang::En, NumberInvalid) => "Please enter a number from 1 to 9999.",

        (Lang::De, NumberTaken) => "Diese Nummer hat schon ein anderer eigener Sender.",
        (Lang::Tr, NumberTaken) => "Bu numara başka bir kanalınızda kullanılıyor.",
        (Lang::En, NumberTaken) => "Another own channel already uses this number.",

        (Lang::De, TooManyChannels) => "Es sind höchstens 50 eigene Sender möglich.",
        (Lang::Tr, TooManyChannels) => "En fazla 50 kanal olabilir.",
        (Lang::En, TooManyChannels) => "At most 50 own channels are possible.",

        (Lang::De, UploadDone) => "Hochladen abgeschlossen. Mit „Auf den Fernseher bringen“ erscheinen die Filme im Programm.",
        (Lang::Tr, UploadDone) => "Yükleme tamamlandı. Filmler „Televizyona aktar“ ile yayına girer.",
        (Lang::En, UploadDone) => "Upload finished. “Send to the TV” puts the films on air.",

        (Lang::De, UploadBadName) => "Diese Datei ist nicht erlaubt. Erlaubt sind Videodateien wie .mp4 oder .mkv.",
        (Lang::Tr, UploadBadName) => "Bu dosyaya izin verilmiyor. .mp4 veya .mkv gibi video dosyaları kullanın.",
        (Lang::En, UploadBadName) => "This file is not allowed. Use video files such as .mp4 or .mkv.",

        (Lang::De, UploadExists) => "Ein Film mit diesem Namen ist schon da.",
        (Lang::Tr, UploadExists) => "Bu adla bir film zaten var.",
        (Lang::En, UploadExists) => "A film with this name already exists.",

        (Lang::De, UploadFailed) => "Hochladen fehlgeschlagen. Ist genug Speicherplatz frei?",
        (Lang::Tr, UploadFailed) => "Yükleme başarısız. Yeterli boş alan var mı?",
        (Lang::En, UploadFailed) => "Upload failed. Is there enough free space?",
        (Lang::De, UploadNeedsInstall) => "Der Fernseher läuft noch von CD, ISO-Datei oder USB-Stick. Dann passen nur kurze Filme (bis 60 MB) in den Arbeitsspeicher, und nach einem Neustart sind sie weg. Bitte zuerst unter „Fernseher und Diagnose“ auf eine Festplatte installieren.",
        (Lang::Tr, UploadNeedsInstall) => "Televizyon hâlâ CD'den, ISO dosyasından veya USB bellekten çalışıyor. Bu durumda belleğe yalnızca kısa filmler (60 MB'a kadar) sığar ve yeniden başlatınca silinir. Lütfen önce „Televizyon ve tanılama“ altından bir sabit diske kurun.",
        (Lang::En, UploadNeedsInstall) => "The TV still runs from a CD, an ISO file or a USB stick. Then only short films (up to 60 MB) fit into memory, and they are gone after a restart. Please install onto a disk first under “TV and diagnostics”.",

        (Lang::De, ConfigUnreadable) => "Die Senderliste auf dem Gerät ist nicht lesbar.",
        (Lang::Tr, ConfigUnreadable) => "Cihazdaki kanal listesi okunamıyor.",
        (Lang::En, ConfigUnreadable) => "The channel list on the device cannot be read.",

        (Lang::De, FilmDeleted) => "Film gelöscht. Mit „Auf den Fernseher bringen“ verschwindet er aus dem Programm.",
        (Lang::Tr, FilmDeleted) => "Film silindi. „Televizyona aktar“ ile yayından kalkar.",
        (Lang::En, FilmDeleted) => "Film deleted. “Send to the TV” takes it off air.",

        (Lang::De, FolderFailed) => "Der Ordner für den Sender konnte nicht angelegt werden.",
        (Lang::Tr, FolderFailed) => "Kanal klasörü oluşturulamadı.",
        (Lang::En, FolderFailed) => "The channel folder could not be created.",

        (Lang::De, LanguageTitle) => "Sprache und Uhrzeit",
        (Lang::Tr, LanguageTitle) => "Dil ve saat",
        (Lang::En, LanguageTitle) => "Language and time",

        (Lang::De, AdsTitle) => "Werbespots",
        (Lang::Tr, AdsTitle) => "Reklamlar",
        (Lang::En, AdsTitle) => "Ad spots",

        (Lang::De, AdsIntro) => "Eigene Spots laufen auf den angehakten eigenen Sendern im Film: nach jeweils so vielen Minuten ein Spot, danach geht der Film genau dort weiter. Im Programm erscheinen sie nicht. Der Fernseher startet beim Speichern kurz neu.",
        (Lang::Tr, AdsIntro) => "Kendi reklamlarınız işaretli kendi kanallarınızda film arasında oynar: belirtilen dakikada bir reklam, ardından film kaldığı yerden devam eder. Yayın akışında görünmezler. Kaydedince televizyon kısa süre yeniden başlar.",
        (Lang::En, AdsIntro) => "Your own spots play on the ticked own channels during films: one spot after every so many minutes, then the film continues exactly where it stopped. They do not appear in the guide. The TV restarts briefly when you save.",

        (Lang::De, AdsInterval) => "Ein Spot nach jeweils … Minuten Film",
        (Lang::Tr, AdsInterval) => "Her … dakika filmde bir reklam",
        (Lang::En, AdsInterval) => "One spot after every … minutes of film",

        (Lang::De, AdsChannels) => "Sender mit Werbung",
        (Lang::Tr, AdsChannels) => "Reklamlı kanallar",
        (Lang::En, AdsChannels) => "Channels with ads",

        (Lang::De, AdsSpots) => "Spots",
        (Lang::Tr, AdsSpots) => "Reklamlar",
        (Lang::En, AdsSpots) => "Spots",

        (Lang::De, AdsPriority) => "Priorität",
        (Lang::Tr, AdsPriority) => "Öncelik",
        (Lang::En, AdsPriority) => "Priority",

        (Lang::De, AdsPriorityHint) => "Priorität 1–10: Ein Spot mit 10 kommt zehnmal so oft wie einer mit 1. Die Auswahl ist zufällig.",
        (Lang::Tr, AdsPriorityHint) => "Öncelik 1–10: 10 olan bir reklam, 1 olandan on kat daha sık gelir. Seçim rastgeledir.",
        (Lang::En, AdsPriorityHint) => "Priority 1–10: a spot with 10 comes ten times as often as one with 1. The choice is random.",

        (Lang::De, AdsNone) => "Noch keine Spots.",
        (Lang::Tr, AdsNone) => "Henüz reklam yok.",
        (Lang::En, AdsNone) => "No spots yet.",

        (Lang::De, AdsUpload) => "Spot hochladen",
        (Lang::Tr, AdsUpload) => "Reklam yükle",
        (Lang::En, AdsUpload) => "Upload a spot",

        (Lang::De, AdsDrop) => "Videodateien auswählen",
        (Lang::Tr, AdsDrop) => "Video dosyaları seçin",
        (Lang::En, AdsDrop) => "Choose video files",

        (Lang::De, AdsUploadHint) => "Höchstens 10 Minuten je Spot. Neue Spots laufen nach dem nächsten Speichern oben.",
        (Lang::Tr, AdsUploadHint) => "Reklam başına en fazla 10 dakika. Yeni reklamlar yukarıda bir sonraki kayıttan sonra oynar.",
        (Lang::En, AdsUploadHint) => "At most 10 minutes per spot. New spots play after the next save above.",

        (Lang::De, AdsDeleted) => "Spot gelöscht. Nach dem nächsten Speichern läuft er nicht mehr.",
        (Lang::Tr, AdsDeleted) => "Reklam silindi. Bir sonraki kayıttan sonra artık oynamaz.",
        (Lang::En, AdsDeleted) => "Spot deleted. It stops after the next save.",

        (Lang::De, AdsInvalid) => "Bitte eine Minutenzahl von 1 bis 360 eingeben.",
        (Lang::Tr, AdsInvalid) => "Lütfen 1 ile 360 arasında bir dakika girin.",
        (Lang::En, AdsInvalid) => "Please enter 1 to 360 minutes.",

        (Lang::De, TimezoneTitle) => "Zeitzone",
        (Lang::Tr, TimezoneTitle) => "Saat dilimi",
        (Lang::En, TimezoneTitle) => "Time zone",

        (Lang::De, TimezoneIntro) => "Uhr und Gebetszeiten des Fernsehers richten sich danach. Der Fernseher startet dafür kurz neu.",
        (Lang::Tr, TimezoneIntro) => "Televizyonun saati ve namaz vakitleri buna göre ayarlanır. Televizyon bunun için kısa süre yeniden başlar.",
        (Lang::En, TimezoneIntro) => "The TV's clock and prayer times follow it. The TV restarts briefly for it.",

        (Lang::De, TimezoneNow) => "Uhrzeit am Fernseher:",
        (Lang::Tr, TimezoneNow) => "Televizyondaki saat:",
        (Lang::En, TimezoneNow) => "Time on the TV:",

        (Lang::De, LanguageIntro) => "Gilt für den Fernseher und diese Verwaltung. Der Fernseher startet dafür kurz neu.",
        (Lang::Tr, LanguageIntro) => "Televizyon ve bu yönetim paneli için geçerlidir. Televizyon bunun için kısa süre yeniden başlar.",
        (Lang::En, LanguageIntro) => "Applies to the TV and this console. The TV restarts briefly for it.",

        (Lang::De, IptvTitle) => "Fernsehsender (IPTV)",
        (Lang::Tr, IptvTitle) => "TV kanalları (IPTV)",
        (Lang::En, IptvTitle) => "TV channels (IPTV)",

        (Lang::De, IptvIntro) => "Die Adresse der Senderliste bekommen Sie von Ihrem IPTV-Anbieter. Der Fernseher startet nach dem Speichern kurz neu.",
        (Lang::Tr, IptvIntro) => "Kanal listesinin adresini IPTV sağlayıcınızdan alırsınız. Kaydettikten sonra televizyon kısa süre yeniden başlar.",
        (Lang::En, IptvIntro) => "Your IPTV provider gives you the channel list address. The TV restarts briefly after saving.",

        (Lang::De, IptvCurrent) => "Eingerichtet bei:",
        (Lang::Tr, IptvCurrent) => "Kayıtlı sağlayıcı:",
        (Lang::En, IptvCurrent) => "Set up with:",

        (Lang::De, IptvNone) => "Noch keine Senderliste eingerichtet.",
        (Lang::Tr, IptvNone) => "Henüz kanal listesi ayarlanmadı.",
        (Lang::En, IptvNone) => "No channel list set up yet.",

        (Lang::De, IptvM3u) => "Adresse der Senderliste (M3U)",
        (Lang::Tr, IptvM3u) => "Kanal listesi adresi (M3U)",
        (Lang::En, IptvM3u) => "Channel list address (M3U)",

        (Lang::De, IptvEpg) => "Adresse der Programmzeitschrift (EPG, optional)",
        (Lang::Tr, IptvEpg) => "Yayın akışı adresi (EPG, isteğe bağlı)",
        (Lang::En, IptvEpg) => "Programme guide address (EPG, optional)",

        (Lang::De, IptvInvalid) => "Bitte eine Adresse eingeben, die mit http:// oder https:// beginnt, ohne Leerzeichen.",
        (Lang::Tr, IptvInvalid) => "Lütfen http:// veya https:// ile başlayan, boşluk içermeyen bir adres girin.",
        (Lang::En, IptvInvalid) => "Please enter an address starting with http:// or https://, without spaces.",

        (Lang::De, RemoteTitle) => "Fernzugriff",
        (Lang::Tr, RemoteTitle) => "Uzaktan erişim",
        (Lang::En, RemoteTitle) => "Remote access",

        (Lang::De, RemoteIntro) => "Im Heimnetz ist diese Verwaltung direkt erreichbar. Von unterwegs geht es über Tailscale (am einfachsten) oder über WireGuard, wo jedes Handy und jeder Laptop einen eigenen Zugang bekommt.",
        (Lang::Tr, RemoteIntro) => "Bu yönetim paneline ev ağından doğrudan ulaşılır. Dışarıdan Tailscale (en kolayı) veya her telefonun ve dizüstü bilgisayarın kendi erişimini aldığı WireGuard ile bağlanılır.",
        (Lang::En, RemoteIntro) => "At home this console is reachable directly. From outside use Tailscale (easiest) or WireGuard, where every phone and laptop gets its own access.",

        (Lang::De, RemoteHome) => "Im Heimnetz:",
        (Lang::Tr, RemoteHome) => "Ev ağında:",
        (Lang::En, RemoteHome) => "At home:",

        (Lang::De, RemoteAway) => "Unterwegs über WireGuard:",
        (Lang::Tr, RemoteAway) => "Dışarıdan WireGuard ile:",
        (Lang::En, RemoteAway) => "Away via WireGuard:",

        (Lang::De, WgDevices) => "Geräte mit Zugang",
        (Lang::Tr, WgDevices) => "Erişimi olan cihazlar",
        (Lang::En, WgDevices) => "Devices with access",

        (Lang::De, WgNone) => "Noch kein Gerät eingerichtet.",
        (Lang::Tr, WgNone) => "Henüz cihaz eklenmedi.",
        (Lang::En, WgNone) => "No device set up yet.",

        (Lang::De, WgAddTitle) => "Neues Gerät hinzufügen",
        (Lang::Tr, WgAddTitle) => "Yeni cihaz ekle",
        (Lang::En, WgAddTitle) => "Add a device",

        (Lang::De, WgName) => "Name des Geräts, z. B. Handy Mikail",
        (Lang::Tr, WgName) => "Cihazın adı, örn. Mikail'in telefonu",
        (Lang::En, WgName) => "Device name, e.g. Mikail's phone",

        (Lang::De, WgEndpoint) => "Adresse Ihres Internetanschlusses (DynDNS-Name oder feste IP, auf Wunsch mit :Port)",
        (Lang::Tr, WgEndpoint) => "İnternet bağlantınızın adresi (DynDNS adı veya sabit IP, isterseniz :port ile)",
        (Lang::En, WgEndpoint) => "Address of your internet connection (DynDNS name or fixed IP, optionally with :port)",

        (Lang::De, WgRouterHint) => "Am Router muss der UDP-Port 51820 an diesen Fernseher weitergeleitet sein.",
        (Lang::Tr, WgRouterHint) => "Modemde UDP port 51820 bu televizyona yönlendirilmiş olmalıdır.",
        (Lang::En, WgRouterHint) => "Your router must forward UDP port 51820 to this TV.",

        (Lang::De, WgAdd) => "Zugang erstellen",
        (Lang::Tr, WgAdd) => "Erişim oluştur",
        (Lang::En, WgAdd) => "Create access",

        (Lang::De, WgRemove) => "Entfernen",
        (Lang::Tr, WgRemove) => "Kaldır",
        (Lang::En, WgRemove) => "Remove",

        (Lang::De, WgInvalid) => "Bitte einen Namen (bis 32 Zeichen, ohne Sonderzeichen) und eine gültige Adresse eingeben.",
        (Lang::Tr, WgInvalid) => "Lütfen bir ad (en fazla 32 karakter, özel karakter olmadan) ve geçerli bir adres girin.",
        (Lang::En, WgInvalid) => "Please enter a name (up to 32 characters, no special characters) and a valid address.",

        (Lang::De, WgPeerTitle) => "Zugang für das neue Gerät",
        (Lang::Tr, WgPeerTitle) => "Yeni cihazın erişimi",
        (Lang::En, WgPeerTitle) => "Access for the new device",

        (Lang::De, WgPeerHint) => "In der WireGuard-App „Tunnel hinzufügen“ und dann „QR-Code scannen“ wählen. Dieser Zugang wird nur jetzt angezeigt.",
        (Lang::Tr, WgPeerHint) => "WireGuard uygulamasında „Tünel ekle“ ve ardından „QR kodu tara“ seçin. Bu erişim yalnızca şimdi gösterilir.",
        (Lang::En, WgPeerHint) => "In the WireGuard app choose “Add tunnel”, then “Scan QR code”. This access is shown only now.",

        (Lang::De, WgPeerDone) => "Fertig, Zugang ausblenden",
        (Lang::Tr, WgPeerDone) => "Tamam, erişimi gizle",
        (Lang::En, WgPeerDone) => "Done, hide the access",

        (Lang::De, WgPeerReady) => "Der Zugang ist eingerichtet.",
        (Lang::Tr, WgPeerReady) => "Erişim oluşturuldu.",
        (Lang::En, WgPeerReady) => "The access is set up.",

        (Lang::De, TsIntro) => "Mit Tailscale erreichen Sie die Verwaltung von überall, ohne Einstellungen am Router. Dafür brauchen Sie ein kostenloses Tailscale-Konto.",
        (Lang::Tr, TsIntro) => "Tailscale ile yönetim paneline modemde ayar yapmadan her yerden ulaşırsınız. Bunun için ücretsiz bir Tailscale hesabı gerekir.",
        (Lang::En, TsIntro) => "With Tailscale you reach the console from anywhere without router settings. You need a free Tailscale account.",

        (Lang::De, TsOff) => "Nicht verbunden.",
        (Lang::Tr, TsOff) => "Bağlı değil.",
        (Lang::En, TsOff) => "Not connected.",

        (Lang::De, TsWaiting) => "Die Anmeldung ist noch nicht abgeschlossen.",
        (Lang::Tr, TsWaiting) => "Giriş henüz tamamlanmadı.",
        (Lang::En, TsWaiting) => "Sign-in is not finished yet.",

        (Lang::De, TsOn) => "Verbunden. Unterwegs erreichbar unter:",
        (Lang::Tr, TsOn) => "Bağlı. Dışarıdan şu adresten ulaşılır:",
        (Lang::En, TsOn) => "Connected. Reachable from anywhere at:",

        (Lang::De, TsConnect) => "Mit Tailscale verbinden",
        (Lang::Tr, TsConnect) => "Tailscale ile bağlan",
        (Lang::En, TsConnect) => "Connect with Tailscale",

        (Lang::De, TsCheck) => "Status prüfen",
        (Lang::Tr, TsCheck) => "Durumu kontrol et",
        (Lang::En, TsCheck) => "Check status",

        (Lang::De, TsDisconnect) => "Tailscale trennen",
        (Lang::Tr, TsDisconnect) => "Tailscale bağlantısını kes",
        (Lang::En, TsDisconnect) => "Disconnect Tailscale",

        (Lang::De, TsLoginTitle) => "Bei Tailscale anmelden",
        (Lang::Tr, TsLoginTitle) => "Tailscale'e giriş yapın",
        (Lang::En, TsLoginTitle) => "Sign in to Tailscale",

        (Lang::De, TsLoginHint) => "Öffnen Sie den Link oder scannen Sie den QR-Code mit dem Handy und melden Sie sich an. Tippen Sie danach auf der Seite Fernzugriff auf „Status prüfen“.",
        (Lang::Tr, TsLoginHint) => "Bağlantıyı açın veya QR kodunu telefonla tarayın ve giriş yapın. Ardından Uzaktan erişim sayfasında „Durumu kontrol et“e dokunun.",
        (Lang::En, TsLoginHint) => "Open the link or scan the QR code with your phone and sign in. Then tap “Check status” on the remote access page.",

        (Lang::De, TsOpen) => "Anmeldeseite öffnen",
        (Lang::Tr, TsOpen) => "Giriş sayfasını aç",
        (Lang::En, TsOpen) => "Open the sign-in page",

        (Lang::De, SystemTitle) => "Fernseher und Diagnose",
        (Lang::Tr, SystemTitle) => "Televizyon ve tanılama",
        (Lang::En, SystemTitle) => "TV and diagnostics",

        (Lang::De, SystemIntro) => "Wenn etwas nicht stimmt: zuerst den Fernseher neu starten. Hilft das nicht, das ganze Gerät.",
        (Lang::Tr, SystemIntro) => "Bir sorun varsa: önce televizyonu yeniden başlatın. İşe yaramazsa tüm cihazı.",
        (Lang::En, SystemIntro) => "If something is wrong: restart the TV first. If that does not help, the whole device.",

        (Lang::De, RestartTv) => "Fernseher neu starten",
        (Lang::Tr, RestartTv) => "Televizyonu yeniden başlat",
        (Lang::En, RestartTv) => "Restart the TV",

        (Lang::De, RestartTvHint) => "Das Bild ist etwa eine halbe Minute weg, danach läuft der letzte Sender wieder.",
        (Lang::Tr, RestartTvHint) => "Görüntü yaklaşık yarım dakika gider, sonra son kanal tekrar açılır.",
        (Lang::En, RestartTvHint) => "The picture is gone for about half a minute, then the last channel plays again.",

        (Lang::De, Reboot) => "Gerät neu starten",
        (Lang::Tr, Reboot) => "Cihazı yeniden başlat",
        (Lang::En, Reboot) => "Restart the device",

        (Lang::De, RebootHint) => "Dauert etwa zwei Minuten. So lange ist diese Seite nicht erreichbar.",
        (Lang::Tr, RebootHint) => "Yaklaşık iki dakika sürer. Bu süre boyunca bu sayfaya ulaşılamaz.",
        (Lang::En, RebootHint) => "Takes about two minutes. This page is unreachable meanwhile.",

        (Lang::De, DiagTitle) => "Diagnose",
        (Lang::Tr, DiagTitle) => "Tanılama",
        (Lang::En, DiagTitle) => "Diagnostics",

        (Lang::De, DiagHint) => "Zeigt, ob alle Teile laufen. Hilfreich, wenn Sie jemanden um Hilfe bitten.",
        (Lang::Tr, DiagHint) => "Tüm parçaların çalışıp çalışmadığını gösterir. Birinden yardım isterken işe yarar.",
        (Lang::En, DiagHint) => "Shows whether all parts are running. Useful when you ask someone for help.",

        (Lang::De, DiagRun) => "Diagnose erstellen",
        (Lang::Tr, DiagRun) => "Tanılama oluştur",
        (Lang::En, DiagRun) => "Run diagnostics",
        (Lang::De, MeasureTitle) => "Senderstart messen",
        (Lang::Tr, MeasureTitle) => "Kanal açılışını ölç",
        (Lang::En, MeasureTitle) => "Measure channel start",
        (Lang::De, LineupTitle) => "Senderliste",
        (Lang::Tr, LineupTitle) => "Kanal listesi",
        (Lang::En, LineupTitle) => "Channel list",
        (Lang::De, StatsTitle) => "Sehstatistik",
        (Lang::Tr, StatsTitle) => "İzleme istatistiği",
        (Lang::En, StatsTitle) => "Viewing statistics",
        (Lang::De, MediaCompress) => "Bestehende Filme komprimieren",
        (Lang::Tr, MediaCompress) => "Mevcut filmleri sıkıştır",
        (Lang::En, MediaCompress) => "Compress existing films",
        (Lang::De, MediaSaved) => "Insgesamt eingespart",
        (Lang::Tr, MediaSaved) => "Toplam kazanç",
        (Lang::En, MediaSaved) => "Total saved",
        (Lang::De, MediaPending) => "Auftrag zur Nachkomprimierung aktiv.",
        (Lang::Tr, MediaPending) => "Sıkıştırma isteği işleniyor.",
        (Lang::En, MediaPending) => "Compression request active.",
        (Lang::De, MediaWarning) => "Früher umgewandelte Filme einmalig ersetzen, wenn die Qualitätsprüfung gelingt und mindestens 20 % Platz frei werden. Bildqualität kann verloren gehen.",
        (Lang::Tr, MediaWarning) => "Daha önce dönüştürülmüş filmler kalite kontrolünden geçerse ve en az %20 yer kazanılırsa bir kez değiştirilsin. Görüntü kalitesi düşebilir.",
        (Lang::En, MediaWarning) => "Replace previously converted films once if they pass the quality check and save at least 20% space. Picture quality may decrease.",
        (Lang::De, MediaTitle) => "Filme aufbereiten",
        (Lang::Tr, MediaTitle) => "Filmleri hazırlama",
        (Lang::En, MediaTitle) => "Preparing films",
        (Lang::De, MediaHint) => "Neue Filme laufen sofort. Im Hintergrund bekommt jeder Film eine gleichmäßige Lautstärke und ein Bild, das die Grafikkarte abspielt ({how}). Der Fernseher hat dabei immer Vorrang.",
        (Lang::Tr, MediaHint) => "Yeni filmler hemen oynar. Arka planda her filmin sesi eşit seviyeye getirilir ve görüntüsü ekran kartının oynatabileceği biçime dönüştürülür ({how}). Televizyon her zaman önceliklidir.",
        (Lang::En, MediaHint) => "New films play at once. In the background every film gets an even loudness and a picture the graphics card plays ({how}). The TV always comes first.",
        (Lang::De, MediaGpu) => "über die Grafikkarte",
        (Lang::Tr, MediaGpu) => "ekran kartıyla",
        (Lang::En, MediaGpu) => "by the graphics card",
        (Lang::De, MediaCpu) => "über den Prozessor",
        (Lang::Tr, MediaCpu) => "işlemciyle",
        (Lang::En, MediaCpu) => "by the processor",
        (Lang::De, MediaReady) => "Filme fertig",
        (Lang::Tr, MediaReady) => "film hazır",
        (Lang::En, MediaReady) => "films done",
        (Lang::De, MediaNow) => "Gerade:",
        (Lang::Tr, MediaNow) => "Şu an:",
        (Lang::En, MediaNow) => "Now:",
        (Lang::De, MediaPaused) => "(pausiert, der Fernseher braucht den Prozessor)",
        (Lang::Tr, MediaPaused) => "(duraklatıldı, televizyon işlemciye ihtiyaç duyuyor)",
        (Lang::En, MediaPaused) => "(paused, the TV needs the processor)",
        (Lang::De, MediaFailed) => "Nicht umwandelbar: {n} – der nächste Versuch ist morgen.",
        (Lang::Tr, MediaFailed) => "Dönüştürülemeyen: {n} – bir sonraki deneme yarın.",
        (Lang::En, MediaFailed) => "Could not convert: {n} – the next try is tomorrow.",
        (Lang::De, StatsIntro) => "Wie lange welcher Sender lief. Gezählt wird nur, solange ein Bild läuft; ob jemand zusieht, weiß der Fernseher nicht. Die Aufzeichnung reicht 13 Monate zurück.",
        (Lang::Tr, StatsIntro) => "Hangi kanalın ne kadar açık kaldığı. Yalnızca görüntü varken sayılır; birinin izleyip izlemediğini televizyon bilemez. Kayıtlar 13 ay geriye gider.",
        (Lang::En, StatsIntro) => "How long each channel ran. Only time with a picture counts; the TV cannot tell whether anyone watches. The log goes back 13 months.",
        (Lang::De, StatsEmpty) => "Noch keine Aufzeichnung. Sie beginnt, sobald der Fernseher einen Sender zeigt.",
        (Lang::Tr, StatsEmpty) => "Henüz kayıt yok. Televizyon bir kanal gösterdiği anda başlar.",
        (Lang::En, StatsEmpty) => "Nothing recorded yet. Recording starts as soon as the TV shows a channel.",
        (Lang::De, StatsChannel) => "Sender",
        (Lang::Tr, StatsChannel) => "Kanal",
        (Lang::En, StatsChannel) => "Channel",
        (Lang::De, Stats24h) => "24 h",
        (Lang::Tr, Stats24h) => "24 sa",
        (Lang::En, Stats24h) => "24 h",
        (Lang::De, Stats7d) => "7 Tage",
        (Lang::Tr, Stats7d) => "7 gün",
        (Lang::En, Stats7d) => "7 days",
        (Lang::De, Stats30d) => "30 Tage",
        (Lang::Tr, Stats30d) => "30 gün",
        (Lang::En, Stats30d) => "30 days",
        (Lang::De, StatsAll) => "Gesamt",
        (Lang::Tr, StatsAll) => "Toplam",
        (Lang::En, StatsAll) => "All",
        (Lang::De, StatsUnit) => "Angaben in Stunden:Minuten.",
        (Lang::Tr, StatsUnit) => "Değerler saat:dakika olarak.",
        (Lang::En, StatsUnit) => "Figures in hours:minutes.",
        (Lang::De, StatsDownload) => "Aufzeichnung herunterladen (CSV)",
        (Lang::Tr, StatsDownload) => "Kaydı indir (CSV)",
        (Lang::En, StatsDownload) => "Download the log (CSV)",
        (Lang::De, LineupIntro) => "Alle Sender in der Reihenfolge auf dem Fernseher. Mit ↑ ↓ verschieben; ein gesperrter Sender ist ausgeblendet. Gestörte Sender sind ausgegraut und werden übersprungen; der Fernseher prüft sie alle 30 Minuten selbst.",
        (Lang::Tr, LineupIntro) => "Televizyondaki sırayla tüm kanallar. ↑ ↓ ile taşıyın; engellenen kanal gizlenir. Arızalı kanallar gri görünür ve atlanır; televizyon onları her 30 dakikada bir kendisi kontrol eder.",
        (Lang::En, LineupIntro) => "All channels in the order the TV shows them. Move them with ↑ ↓; a blocked channel is hidden. Faulty channels are grey and skipped; the TV checks them itself every 30 minutes.",
        (Lang::De, LineupEmpty) => "Der Fernseher hat seine Senderliste noch nicht gemeldet. Bitte nach dem nächsten Start des Fernsehers erneut öffnen.",
        (Lang::Tr, LineupEmpty) => "Televizyon kanal listesini henüz bildirmedi. Lütfen televizyonun bir sonraki açılışından sonra tekrar açın.",
        (Lang::En, LineupEmpty) => "The TV has not reported its channel list yet. Please open this again after the TV's next start.",
        (Lang::De, LineupInternet) => "Internet",
        (Lang::Tr, LineupInternet) => "İnternet",
        (Lang::En, LineupInternet) => "Internet",
        (Lang::De, LineupOwn) => "Eigener Sender",
        (Lang::Tr, LineupOwn) => "Kendi kanalı",
        (Lang::En, LineupOwn) => "Own channel",
        (Lang::De, LineupBlocked) => "gesperrt",
        (Lang::Tr, LineupBlocked) => "engelli",
        (Lang::En, LineupBlocked) => "blocked",
        (Lang::De, LineupDead) => "gestört",
        (Lang::Tr, LineupDead) => "arızalı",
        (Lang::En, LineupDead) => "not working",
        (Lang::De, LineupRelease) => "Wieder freigeben",
        (Lang::Tr, LineupRelease) => "Tekrar aç",
        (Lang::En, LineupRelease) => "Allow again",
        (Lang::De, LineupBlock) => "Sperren",
        (Lang::Tr, LineupBlock) => "Engelle",
        (Lang::En, LineupBlock) => "Block",
        (Lang::De, LineupUnblock) => "Freigeben",
        (Lang::Tr, LineupUnblock) => "Engeli kaldır",
        (Lang::En, LineupUnblock) => "Unblock",
        (Lang::De, LineupSave) => "Speichern",
        (Lang::Tr, LineupSave) => "Kaydet",
        (Lang::En, LineupSave) => "Save",
        (Lang::De, LineupUnsaved) => "Noch nicht gespeichert.",
        (Lang::Tr, LineupUnsaved) => "Henüz kaydedilmedi.",
        (Lang::En, LineupUnsaved) => "Not saved yet.",
        (Lang::De, LineupHint) => "Beim Speichern startet der Fernseher neu (etwa 30 Sekunden).",
        (Lang::Tr, LineupHint) => "Kaydedince televizyon yeniden başlar (yaklaşık 30 saniye).",
        (Lang::En, LineupHint) => "Saving restarts the TV (about 30 seconds).",
        (Lang::De, LineupChanged) => "Die Senderliste hat sich inzwischen geändert. Bitte noch einmal.",
        (Lang::Tr, LineupChanged) => "Kanal listesi bu arada değişti. Lütfen tekrar deneyin.",
        (Lang::En, LineupChanged) => "The channel list changed meanwhile. Please try again.",
        (Lang::De, MeasureHint) => "Misst für die ersten Sender, wie schnell der Anbieter antwortet und Bild liefert (Namensauflösung, Verbindung über IPv4 und IPv6, Qualitätsstufen, Ladezeit eines Videostücks). Dauert etwa zwei Minuten; danach steht das Ergebnis hier als Textdatei zum Herunterladen. Zugangsdaten stehen nicht darin.",
        (Lang::Tr, MeasureHint) => "İlk kanallar için sağlayıcının ne kadar hızlı yanıt verip görüntü gönderdiğini ölçer (ad çözümleme, IPv4 ve IPv6 bağlantısı, kalite seviyeleri, bir video parçasının yüklenme süresi). Yaklaşık iki dakika sürer; ardından sonuç burada metin dosyası olarak indirilebilir. Erişim bilgileri içermez.",
        (Lang::En, MeasureHint) => "Measures for the first channels how quickly the provider answers and delivers a picture (name lookup, connection over IPv4 and IPv6, quality levels, time to load a piece of video). Takes about two minutes; the result can then be downloaded here as a text file. It contains no access credentials.",
        (Lang::De, MeasureRun) => "Messung starten",
        (Lang::Tr, MeasureRun) => "Ölçümü başlat",
        (Lang::En, MeasureRun) => "Start measurement",
        (Lang::De, MeasureDownload) => "Letztes Messergebnis herunterladen",
        (Lang::Tr, MeasureDownload) => "Son ölçüm sonucunu indir",
        (Lang::En, MeasureDownload) => "Download the last measurement",

        (Lang::De, DiagUptime) => "Läuft seit",
        (Lang::Tr, DiagUptime) => "Çalışma süresi",
        (Lang::En, DiagUptime) => "Running for",

        (Lang::De, DiagHours) => "Std.",
        (Lang::Tr, DiagHours) => "sa",
        (Lang::En, DiagHours) => "h",

        (Lang::De, DiagMinutes) => "Min.",
        (Lang::Tr, DiagMinutes) => "dk",
        (Lang::En, DiagMinutes) => "min",

        (Lang::De, DiagMedia) => "Speicher für Filme",
        (Lang::Tr, DiagMedia) => "Filmler için alan",
        (Lang::En, DiagMedia) => "Storage for films",

        (Lang::De, DiagFreeOf) => "frei von",
        (Lang::Tr, DiagFreeOf) => "boş, toplam",
        (Lang::En, DiagFreeOf) => "free of",

        (Lang::De, DiagSystem) => "System",
        (Lang::Tr, DiagSystem) => "Sistem",
        (Lang::En, DiagSystem) => "System",

        (Lang::De, DiagFailed) => "Dienste mit Fehlern",
        (Lang::Tr, DiagFailed) => "Hatalı servisler",
        (Lang::En, DiagFailed) => "Services with errors",

        (Lang::De, DiagNone) => "keine",
        (Lang::Tr, DiagNone) => "yok",
        (Lang::En, DiagNone) => "none",

        (Lang::De, UnitTv) => "Fernsehbild",
        (Lang::Tr, UnitTv) => "Televizyon görüntüsü",
        (Lang::En, UnitTv) => "TV picture",

        (Lang::De, UnitGuard) => "Senderwächter",
        (Lang::Tr, UnitGuard) => "Kanal bekçisi",
        (Lang::En, UnitGuard) => "Channel guard",

        (Lang::De, UnitConsole) => "Verwaltung",
        (Lang::Tr, UnitConsole) => "Yönetim paneli",
        (Lang::En, UnitConsole) => "Console",

        (Lang::De, StateActive) => "läuft",
        (Lang::Tr, StateActive) => "çalışıyor",
        (Lang::En, StateActive) => "running",

        (Lang::De, StateInactive) => "aus",
        (Lang::Tr, StateInactive) => "kapalı",
        (Lang::En, StateInactive) => "off",

        (Lang::De, StateFailed) => "Fehler",
        (Lang::Tr, StateFailed) => "hata",
        (Lang::En, StateFailed) => "error",

        (Lang::De, StateOther) => "unbekannt",
        (Lang::Tr, StateOther) => "bilinmiyor",
        (Lang::En, StateOther) => "unknown",

        (Lang::De, DiagDone) => "Stand: gerade eben.",
        (Lang::Tr, DiagDone) => "Durum: şu an.",
        (Lang::En, DiagDone) => "Status: just now.",

        (Lang::De, UpdTitle) => "Updates",
        (Lang::Tr, UpdTitle) => "Güncellemeler",
        (Lang::En, UpdTitle) => "Updates",

        (Lang::De, UpdIntro) => "Neue Versionen werden nur mit gültiger Signatur installiert. Startet eine neue Version nicht richtig, kehrt der Fernseher von selbst zur vorherigen zurück. Ihre Sender, Filme und Einstellungen bleiben erhalten.",
        (Lang::Tr, UpdIntro) => "Yeni sürümler yalnızca geçerli imzayla yüklenir. Yeni sürüm düzgün başlamazsa televizyon kendiliğinden önceki sürüme döner. Kanallarınız, filmleriniz ve ayarlarınız korunur.",
        (Lang::En, UpdIntro) => "New versions are only installed with a valid signature. If a new version does not start properly, the TV returns to the previous one by itself. Your channels, films and settings are kept.",

        (Lang::De, UpdCurrent) => "Installierte Version:",
        (Lang::Tr, UpdCurrent) => "Yüklü sürüm:",
        (Lang::En, UpdCurrent) => "Installed version:",

        (Lang::De, UpdAvailable) => "Neue Version verfügbar:",
        (Lang::Tr, UpdAvailable) => "Yeni sürüm mevcut:",
        (Lang::En, UpdAvailable) => "New version available:",

        (Lang::De, UpdUpToDate) => "Der Fernseher ist auf dem neuesten Stand.",
        (Lang::Tr, UpdUpToDate) => "Televizyon güncel.",
        (Lang::En, UpdUpToDate) => "The TV is up to date.",

        (Lang::De, UpdChecking) => "Suche nach Updates …",
        (Lang::Tr, UpdChecking) => "Güncellemeler aranıyor …",
        (Lang::En, UpdChecking) => "Looking for updates …",

        (Lang::De, UpdDownloading) => "Das Update wird geladen:",
        (Lang::Tr, UpdDownloading) => "Güncelleme indiriliyor:",
        (Lang::En, UpdDownloading) => "Downloading the update:",

        (Lang::De, UpdRestarting) => "Das Update ist geladen. Der Fernseher startet jetzt neu und probiert die neue Version aus.",
        (Lang::Tr, UpdRestarting) => "Güncelleme indirildi. Televizyon şimdi yeniden başlıyor ve yeni sürümü deniyor.",
        (Lang::En, UpdRestarting) => "The update is downloaded. The TV now restarts and tries the new version.",

        (Lang::De, UpdFailed) => "Das hat nicht geklappt:",
        (Lang::Tr, UpdFailed) => "Bu işe yaramadı:",
        (Lang::En, UpdFailed) => "That did not work:",

        (Lang::De, UpdErrUnreachable) => "Keine Verbindung zum Update-Server.",
        (Lang::Tr, UpdErrUnreachable) => "Güncelleme sunucusuna bağlantı yok.",
        (Lang::En, UpdErrUnreachable) => "No connection to the update server.",

        (Lang::De, UpdErrBadImage) => "Die geladene Datei war beschädigt. Bitte später noch einmal versuchen.",
        (Lang::Tr, UpdErrBadImage) => "İndirilen dosya bozuktu. Lütfen daha sonra tekrar deneyin.",
        (Lang::En, UpdErrBadImage) => "The downloaded file was damaged. Please try again later.",

        (Lang::De, UpdErrNoSpace) => "Nicht genug Platz für das Update.",
        (Lang::Tr, UpdErrNoSpace) => "Güncelleme için yeterli yer yok.",
        (Lang::En, UpdErrNoSpace) => "Not enough space for the update.",

        (Lang::De, UpdErrNoPartition) => "Auf diesem Gerät ist kein Platz für Updates eingerichtet. Dafür muss es einmal neu installiert werden.",
        (Lang::Tr, UpdErrNoPartition) => "Bu cihazda güncellemeler için yer ayrılmamış. Bunun için bir kez yeniden kurulması gerekir.",
        (Lang::En, UpdErrNoPartition) => "This device has no space set up for updates. It needs to be installed once more for that.",

        (Lang::De, UpdErrDidNotStart) => "Die neue Version ist nicht richtig gestartet. Der Fernseher läuft wieder mit der vorherigen Version.",
        (Lang::Tr, UpdErrDidNotStart) => "Yeni sürüm düzgün başlamadı. Televizyon yine önceki sürümle çalışıyor.",
        (Lang::En, UpdErrDidNotStart) => "The new version did not start properly. The TV runs the previous version again.",

        (Lang::De, UpdErrOther) => "Unbekannter Fehler.",
        (Lang::Tr, UpdErrOther) => "Bilinmeyen hata.",
        (Lang::En, UpdErrOther) => "Unknown error.",

        (Lang::De, UpdErrNeedsUefi) => "Updates gehen nur, wenn der Rechner im UEFI-Modus startet. Bitte im BIOS-Setup UEFI einstellen und neu installieren.",
        (Lang::Tr, UpdErrNeedsUefi) => "Güncellemeler yalnızca bilgisayar UEFI modunda başlarsa çalışır. Lütfen BIOS ayarlarında UEFI'yi seçip yeniden kurun.",
        (Lang::En, UpdErrNeedsUefi) => "Updates only work when the computer starts in UEFI mode. Please choose UEFI in the firmware setup and install again.",

        (Lang::De, DiagVersion) => "Version",
        (Lang::Tr, DiagVersion) => "Sürüm",
        (Lang::En, DiagVersion) => "Version",

        (Lang::De, DiagStartedFrom) => "Gestartet von",
        (Lang::Tr, DiagStartedFrom) => "Başlatıldığı yer",
        (Lang::En, DiagStartedFrom) => "Started from",

        (Lang::De, DiagFromCd) => "CD oder ISO-Datei – nichts wird dauerhaft gespeichert",
        (Lang::Tr, DiagFromCd) => "CD veya ISO dosyası – hiçbir şey kalıcı olarak kaydedilmez",
        (Lang::En, DiagFromCd) => "CD or ISO file – nothing is kept",

        (Lang::De, DiagFromDisk) => "Festplatte oder USB-Stick",
        (Lang::Tr, DiagFromDisk) => "Sabit disk veya USB bellek",
        (Lang::En, DiagFromDisk) => "Disk or USB stick",

        (Lang::De, DiagKept) => "Einstellungen und Filme bleiben erhalten",
        (Lang::Tr, DiagKept) => "Ayarlar ve filmler korunur",
        (Lang::En, DiagKept) => "Settings and films are kept",

        (Lang::De, Yes) => "ja",
        (Lang::Tr, Yes) => "evet",
        (Lang::En, Yes) => "yes",

        (Lang::De, No) => "nein",
        (Lang::Tr, No) => "hayır",
        (Lang::En, No) => "no",

        (Lang::De, DiagFilms) => "Filme der eigenen Sender",
        (Lang::Tr, DiagFilms) => "Kendi kanallarınızın filmleri",
        (Lang::En, DiagFilms) => "Films of your own channels",

        (Lang::De, DiagSeconds) => "Sekunden",
        (Lang::Tr, DiagSeconds) => "saniye",
        (Lang::En, DiagSeconds) => "seconds",

        (Lang::De, DiagLog) => "Protokoll für den Support",
        (Lang::Tr, DiagLog) => "Destek için kayıt",
        (Lang::En, DiagLog) => "Log for support",

        (Lang::De, DiagLogHint) => "Bei Problemen diesen Text markieren, kopieren und mitschicken. Adressen sind gekürzt, Passwörter und Zugangsdaten sind nicht enthalten.",
        (Lang::Tr, DiagLogHint) => "Sorun olursa bu metni seçin, kopyalayın ve gönderin. Adresler kısaltılmıştır, şifreler ve erişim bilgileri yer almaz.",
        (Lang::En, DiagLogHint) => "If something is wrong, select this text, copy it and send it along. Addresses are shortened; passwords and credentials are not included.",

        (Lang::De, InstTitle) => "Auf Festplatte installieren",
        (Lang::Tr, InstTitle) => "Sabit diske kur",
        (Lang::En, InstTitle) => "Install to disk",

        (Lang::De, InstIntro) => "Läuft der Fernseher von einer CD, einer ISO-Datei oder einem USB-Stick, wird er hier fest auf eine Festplatte installiert. Ihr Passwort, Ihre Sender, Filme und Einstellungen werden mitgenommen.",
        (Lang::Tr, InstIntro) => "Televizyon bir CD'den, ISO dosyasından veya USB bellekten çalışıyorsa burada kalıcı olarak bir sabit diske kurulur. Şifreniz, kanallarınız, filmleriniz ve ayarlarınız da aktarılır.",
        (Lang::En, InstIntro) => "If the TV runs from a CD, an ISO file or a USB stick, this installs it permanently onto a disk. Your password, channels, films and settings are taken along.",

        (Lang::De, InstChoose) => "Festplatte auswählen:",
        (Lang::Tr, InstChoose) => "Sabit diski seçin:",
        (Lang::En, InstChoose) => "Choose the disk:",

        (Lang::De, InstNone) => "Keine passende Festplatte gefunden (mindestens 8 GB, nicht in Benutzung).",
        (Lang::Tr, InstNone) => "Uygun sabit disk bulunamadı (en az 8 GB, kullanımda olmayan).",
        (Lang::En, InstNone) => "No suitable disk found (at least 8 GB, not in use).",

        (Lang::De, InstConfirm) => "Mir ist klar, dass alles auf dieser Festplatte gelöscht wird.",
        (Lang::Tr, InstConfirm) => "Bu sabit diskteki her şeyin silineceğini anlıyorum.",
        (Lang::En, InstConfirm) => "I understand that everything on this disk will be erased.",

        (Lang::De, InstStart) => "Jetzt installieren",
        (Lang::Tr, InstStart) => "Şimdi kur",
        (Lang::En, InstStart) => "Install now",

        (Lang::De, InstNeedConfirm) => "Bitte eine Festplatte auswählen und das Löschen bestätigen.",
        (Lang::Tr, InstNeedConfirm) => "Lütfen bir sabit disk seçin ve silmeyi onaylayın.",
        (Lang::En, InstNeedConfirm) => "Please choose a disk and confirm the erasing.",

        (Lang::De, InstCopying) => "Wird installiert:",
        (Lang::Tr, InstCopying) => "Kuruluyor:",
        (Lang::En, InstCopying) => "Installing:",

        (Lang::De, InstPartitioning) => "Speicher für Einstellungen, Filme und Updates wird eingerichtet …",
        (Lang::Tr, InstPartitioning) => "Ayarlar, filmler ve güncellemeler için alan hazırlanıyor …",
        (Lang::En, InstPartitioning) => "Setting up space for settings, films and updates …",

        (Lang::De, InstDone) => "Fertig. Bitte jetzt die CD, ISO-Datei oder den USB-Stick entfernen und den Fernseher neu starten.",
        (Lang::Tr, InstDone) => "Tamam. Lütfen şimdi CD'yi, ISO dosyasını veya USB belleği çıkarın ve televizyonu yeniden başlatın.",
        (Lang::En, InstDone) => "Done. Please remove the CD, ISO file or USB stick now and restart the TV.",

        (Lang::De, InstFailed) => "Die Installation hat nicht geklappt:",
        (Lang::Tr, InstFailed) => "Kurulum başarısız oldu:",
        (Lang::En, InstFailed) => "The installation did not work:",

        (Lang::De, InstErrSmall) => "Die Festplatte ist zu klein (mindestens 8 GB).",
        (Lang::Tr, InstErrSmall) => "Sabit disk çok küçük (en az 8 GB).",
        (Lang::En, InstErrSmall) => "The disk is too small (at least 8 GB).",

        (Lang::De, InstErrInUse) => "Diese Festplatte wird gerade benutzt.",
        (Lang::Tr, InstErrInUse) => "Bu sabit disk şu anda kullanımda.",
        (Lang::En, InstErrInUse) => "This disk is in use.",

        (Lang::De, InstErrSource) => "Das laufende System lässt sich nicht kopieren.",
        (Lang::Tr, InstErrSource) => "Çalışan sistem kopyalanamıyor.",
        (Lang::En, InstErrSource) => "The running system cannot be copied.",

        (Lang::De, UpdLastCheck) => "Zuletzt geprüft (UTC):",
        (Lang::Tr, UpdLastCheck) => "Son kontrol (UTC):",
        (Lang::En, UpdLastCheck) => "Last checked (UTC):",

        (Lang::De, UpdCheck) => "Nach Updates suchen",
        (Lang::Tr, UpdCheck) => "Güncellemeleri ara",
        (Lang::En, UpdCheck) => "Check for updates",

        (Lang::De, UpdInstall) => "Update installieren",
        (Lang::Tr, UpdInstall) => "Güncellemeyi yükle",
        (Lang::En, UpdInstall) => "Install the update",

        (Lang::De, UpdInstallHint) => "Dauert einige Minuten. Danach startet der Fernseher einmal neu.",
        (Lang::Tr, UpdInstallHint) => "Birkaç dakika sürer. Ardından televizyon bir kez yeniden başlar.",
        (Lang::En, UpdInstallHint) => "Takes a few minutes. Then the TV restarts once.",

        (Lang::De, V6Title) => "IPv6-Fernzugriff",
        (Lang::Tr, V6Title) => "IPv6 uzaktan erişim",
        (Lang::En, V6Title) => "IPv6 remote access",

        (Lang::De, V6Intro) => "Bei DS-Lite hat der Anschluss keine eigene IPv4-Adresse. WireGuard erreicht Dede TV dann über die IPv6-Adresse des Geräts.",
        (Lang::Tr, V6Intro) => "DS-Lite bağlantısında kendi IPv4 adresi yoktur. WireGuard, Dede TV'ye cihazın IPv6 adresi üzerinden ulaşır.",
        (Lang::En, V6Intro) => "With DS-Lite the connection has no IPv4 address of its own. WireGuard then reaches Dede TV through the device's IPv6 address.",

        (Lang::De, V6Address) => "IPv6-Adresse dieses Geräts:",
        (Lang::Tr, V6Address) => "Bu cihazın IPv6 adresi:",
        (Lang::En, V6Address) => "This device's IPv6 address:",

        (Lang::De, V6NoAddress) => "Dieses Gerät hat keine öffentliche IPv6-Adresse. Prüfe, ob IPv6 im Router eingeschaltet ist.",
        (Lang::Tr, V6NoAddress) => "Bu cihazın genel bir IPv6 adresi yok. Modemde IPv6'nın açık olup olmadığını kontrol edin.",
        (Lang::En, V6NoAddress) => "This device has no public IPv6 address. Check that IPv6 is switched on in the router.",

        (Lang::De, V6Router) => "Router bei diesem Gerät",
        (Lang::Tr, V6Router) => "Bu cihazdaki modem",
        (Lang::En, V6Router) => "Router at this device",

        (Lang::De, V6Name) => "Name für den Zugriff von unterwegs (DynDNS oder MyFRITZ!)",
        (Lang::Tr, V6Name) => "Dışarıdan erişim için ad (DynDNS veya MyFRITZ!)",
        (Lang::En, V6Name) => "Name for access from elsewhere (DynDNS or MyFRITZ!)",

        (Lang::De, V6NameHint) => "Wird bei neuen WireGuard-Geräten als Adresse vorgeschlagen.",
        (Lang::Tr, V6NameHint) => "Yeni WireGuard cihazlarında adres olarak önerilir.",
        (Lang::En, V6NameHint) => "Suggested as the address for new WireGuard devices.",

        (Lang::De, V6NameInvalid) => "Bitte einen gültigen Namen eingeben, z. B. opa.dedyn.io.",
        (Lang::Tr, V6NameInvalid) => "Lütfen geçerli bir ad girin, ör. opa.dedyn.io.",
        (Lang::En, V6NameInvalid) => "Please enter a valid name, e.g. opa.dedyn.io.",

        (Lang::De, V6GuideTitle) => "Einrichtung am Router",
        (Lang::Tr, V6GuideTitle) => "Modemde ayar",
        (Lang::En, V6GuideTitle) => "Router setup",

        (Lang::De, V6Vf1) => "Im Browser die Vodafone Station öffnen (meist http://192.168.0.1) und anmelden.",
        (Lang::Tr, V6Vf1) => "Tarayıcıda Vodafone Station'ı açın (genellikle http://192.168.0.1) ve giriş yapın.",
        (Lang::En, V6Vf1) => "Open the Vodafone Station in a browser (usually http://192.168.0.1) and sign in.",

        (Lang::De, V6Vf2) => "Den Bereich „IPv6 Host Exposure“ öffnen (bei der Port-Weiterleitung; der Name kann je nach Modell abweichen).",
        (Lang::Tr, V6Vf2) => "„IPv6 Host Exposure“ bölümünü açın (port yönlendirme altında; adı modele göre farklı olabilir).",
        (Lang::En, V6Vf2) => "Open “IPv6 Host Exposure” (next to port forwarding; the name may differ by model).",

        (Lang::De, V6Vf3) => "Dieses Gerät (dede-tv) wählen, Protokoll UDP, Port 51820 eintragen und speichern.",
        (Lang::Tr, V6Vf3) => "Bu cihazı (dede-tv) seçin, protokol UDP, port 51820 girin ve kaydedin.",
        (Lang::En, V6Vf3) => "Choose this device (dede-tv), protocol UDP, port 51820, and save.",

        (Lang::De, V6Vf4) => "Die Station kümmert sich nicht um einen festen Namen: unten DynDNS einrichten und den Namen oben eintragen.",
        (Lang::Tr, V6Vf4) => "Station sabit bir adla ilgilenmez: aşağıda DynDNS'i kurun ve adı yukarıya yazın.",
        (Lang::En, V6Vf4) => "The Station does not keep a fixed name: set up DynDNS below and enter the name above.",

        (Lang::De, V6VfWarn) => "Achtung: Bei vielen Vodafone Stations kommt UDP trotz Freigabe nicht durch (bekannter Firmwarefehler). Klappt WireGuard nicht, hilft eine FRITZ!Box oder Tailscale.",
        (Lang::Tr, V6VfWarn) => "Dikkat: Birçok Vodafone Station'da izin verilse de UDP geçmiyor (bilinen yazılım hatası). WireGuard çalışmazsa FRITZ!Box veya Tailscale kullanın.",
        (Lang::En, V6VfWarn) => "Note: on many Vodafone Stations UDP does not pass despite the rule (known firmware bug). If WireGuard does not work, a FRITZ!Box or Tailscale helps.",

        (Lang::De, V6Fb1) => "Im Browser die FRITZ!Box öffnen (http://fritz.box) und anmelden.",
        (Lang::Tr, V6Fb1) => "Tarayıcıda FRITZ!Box'ı açın (http://fritz.box) ve giriş yapın.",
        (Lang::En, V6Fb1) => "Open the FRITZ!Box in a browser (http://fritz.box) and sign in.",

        (Lang::De, V6Fb2) => "„Internet“ → „Freigaben“ → „Portfreigaben“ → „Gerät für Freigaben hinzufügen“ → dieses Gerät (dede-tv) wählen.",
        (Lang::Tr, V6Fb2) => "„Internet“ → „Freigaben“ → „Portfreigaben“ → „Gerät für Freigaben hinzufügen“ → bu cihazı (dede-tv) seçin.",
        (Lang::En, V6Fb2) => "“Internet” → “Permit Access” → “Port Sharing” → “Add Device for Sharing” → choose this device (dede-tv).",

        (Lang::De, V6Fb3) => "„Neue Freigabe“ → „Portfreigabe“: Protokoll UDP, Port 51820, „Freigabe aktivieren für IPv6“ anhaken und speichern.",
        (Lang::Tr, V6Fb3) => "„Neue Freigabe“ → „Portfreigabe“: protokol UDP, port 51820, „Freigabe aktivieren für IPv6“ işaretleyin ve kaydedin.",
        (Lang::En, V6Fb3) => "“New Sharing” → “Port Sharing”: protocol UDP, port 51820, tick “Enable sharing for IPv6” and save.",

        (Lang::De, V6Fb4) => "MyFRITZ! einrichten und den MyFRITZ!-Namen dieses Geräts (z. B. dede-tv.xxxx.myfritz.net, steht bei der Freigabe) oben eintragen. DynDNS ist dann nicht nötig.",
        (Lang::Tr, V6Fb4) => "MyFRITZ!'i kurun ve bu cihazın MyFRITZ! adını (ör. dede-tv.xxxx.myfritz.net, paylaşımda yazar) yukarıya yazın. O zaman DynDNS gerekmez.",
        (Lang::En, V6Fb4) => "Set up MyFRITZ! and enter this device's MyFRITZ! name (e.g. dede-tv.xxxx.myfritz.net, shown with the sharing) above. DynDNS is then not needed.",

        (Lang::De, V6DynTitle) => "DynDNS (Name folgt der IPv6-Adresse)",
        (Lang::Tr, V6DynTitle) => "DynDNS (ad IPv6 adresini takip eder)",
        (Lang::En, V6DynTitle) => "DynDNS (name follows the IPv6 address)",

        (Lang::De, V6DynHint) => "Zum Beispiel kostenlos bei deSEC (desec.io): Namen anlegen, Token erzeugen und diese Update-Adresse eintragen:",
        (Lang::Tr, V6DynHint) => "Örneğin deSEC'te (desec.io) ücretsiz: ad oluşturun, token alın ve şu güncelleme adresini girin:",
        (Lang::En, V6DynHint) => "For example free at deSEC (desec.io): create a name and a token, then enter this update address:",

        (Lang::De, V6DynUrl) => "Update-Adresse (mit <ipv6>, wird nicht wieder angezeigt)",
        (Lang::Tr, V6DynUrl) => "Güncelleme adresi (<ipv6> ile, tekrar gösterilmez)",
        (Lang::En, V6DynUrl) => "Update address (with <ipv6>, not shown again)",

        (Lang::De, V6DynStatus) => "DynDNS ist eingerichtet. Letzte Aktualisierung:",
        (Lang::Tr, V6DynStatus) => "DynDNS kurulu. Son güncelleme:",
        (Lang::En, V6DynStatus) => "DynDNS is set up. Last update:",

        (Lang::De, V6DynOk) => "erfolgreich",
        (Lang::Tr, V6DynOk) => "başarılı",
        (Lang::En, V6DynOk) => "successful",

        (Lang::De, V6DynFailed) => "fehlgeschlagen",
        (Lang::Tr, V6DynFailed) => "başarısız",
        (Lang::En, V6DynFailed) => "failed",

        (Lang::De, V6DynNoIpv6) => "keine IPv6-Adresse",
        (Lang::Tr, V6DynNoIpv6) => "IPv6 adresi yok",
        (Lang::En, V6DynNoIpv6) => "no IPv6 address",

        (Lang::De, V6DynPending) => "läuft gleich",
        (Lang::Tr, V6DynPending) => "birazdan çalışır",
        (Lang::En, V6DynPending) => "runs shortly",

        (Lang::De, V6DynOff) => "DynDNS ausschalten",
        (Lang::Tr, V6DynOff) => "DynDNS'i kapat",
        (Lang::En, V6DynOff) => "Switch DynDNS off",

        (Lang::De, V6UrlInvalid) => "Bitte eine https-Adresse eingeben, die <ipv6> enthält.",
        (Lang::Tr, V6UrlInvalid) => "Lütfen <ipv6> içeren bir https adresi girin.",
        (Lang::En, V6UrlInvalid) => "Please enter an https address that contains <ipv6>.",

        (Lang::De, V6Link) => "IPv6-Fernzugriff einrichten (DS-Lite)",
        (Lang::Tr, V6Link) => "IPv6 uzaktan erişimi kur (DS-Lite)",
        (Lang::En, V6Link) => "Set up IPv6 remote access (DS-Lite)",

        (Lang::De, CtlTitle) => "Fernbedienung und Lautstärke",
        (Lang::Tr, CtlTitle) => "Kumanda ve ses",
        (Lang::En, CtlTitle) => "Remote control and volume",

        (Lang::De, CtlIntro) => "Nur Tasten, die hier zugeordnet sind, wirken. Die Maus- und Zeigerfunktion der Fernbedienung ist aus.",
        (Lang::Tr, CtlIntro) => "Yalnızca burada atanan tuşlar çalışır. Kumandanın fare ve imleç işlevi kapalıdır.",
        (Lang::En, CtlIntro) => "Only keys assigned here do anything. The remote's mouse and pointer function is off.",

        (Lang::De, CtlVolumeTitle) => "Lautstärke",
        (Lang::Tr, CtlVolumeTitle) => "Ses",
        (Lang::En, CtlVolumeTitle) => "Volume",

        (Lang::De, CtlVolumeHint) => "Stelle den Fernseher selbst einmal auf eine feste, gut hörbare Lautstärke. Danach regelt nur noch Dede TV.",
        (Lang::Tr, CtlVolumeHint) => "Televizyonun kendisini bir kez sabit, iyi duyulan bir sese ayarlayın. Sonra sesi yalnızca Dede TV ayarlar.",
        (Lang::En, CtlVolumeHint) => "Set the TV itself once to a fixed, clearly audible volume. From then on only Dede TV adjusts it.",

        (Lang::De, CtlStart) => "Lautstärke nach dem Einschalten (%)",
        (Lang::Tr, CtlStart) => "Açılıştaki ses (%)",
        (Lang::En, CtlStart) => "Volume after switching on (%)",

        (Lang::De, CtlMax) => "Höchste Lautstärke (%)",
        (Lang::Tr, CtlMax) => "En yüksek ses (%)",
        (Lang::En, CtlMax) => "Highest volume (%)",

        (Lang::De, CtlSave) => "Speichern",
        (Lang::Tr, CtlSave) => "Kaydet",
        (Lang::En, CtlSave) => "Save",

        (Lang::De, CtlVolumeInvalid) => "Bitte Zahlen eingeben: höchste Lautstärke 10 bis 100, Start nicht darüber.",
        (Lang::Tr, CtlVolumeInvalid) => "Lütfen sayı girin: en yüksek ses 10 ile 100 arası, başlangıç bunu geçmesin.",
        (Lang::En, CtlVolumeInvalid) => "Please enter numbers: highest volume 10 to 100, start not above it.",

        (Lang::De, CtlKeysTitle) => "Tasten",
        (Lang::Tr, CtlKeysTitle) => "Tuşlar",
        (Lang::En, CtlKeysTitle) => "Keys",

        (Lang::De, CtlLearnHint) => "Auf „Zuordnen“ tippen und innerhalb von 20 Sekunden die gewünschte Taste auf der Fernbedienung drücken.",
        (Lang::Tr, CtlLearnHint) => "„Ata“ya dokunun ve 20 saniye içinde kumandada istediğiniz tuşa basın.",
        (Lang::En, CtlLearnHint) => "Tap “Assign” and press the key on the remote within 20 seconds.",

        (Lang::De, CtlLearn) => "Zuordnen",
        (Lang::Tr, CtlLearn) => "Ata",
        (Lang::En, CtlLearn) => "Assign",

        (Lang::De, CtlClear) => "Entfernen",
        (Lang::Tr, CtlClear) => "Kaldır",
        (Lang::En, CtlClear) => "Remove",

        (Lang::De, CtlClearAll) => "Alle Tasten entfernen",
        (Lang::Tr, CtlClearAll) => "Tüm tuşları kaldır",
        (Lang::En, CtlClearAll) => "Remove all keys",

        (Lang::De, CtlNone) => "nicht belegt",
        (Lang::Tr, CtlNone) => "atanmadı",
        (Lang::En, CtlNone) => "not assigned",

        (Lang::De, CtlRemote) => "Fernbedienung:",
        (Lang::Tr, CtlRemote) => "Kumanda:",
        (Lang::En, CtlRemote) => "Remote:",

        (Lang::De, CtlLearned) => "Taste erkannt und zugeordnet:",
        (Lang::Tr, CtlLearned) => "Tuş tanındı ve atandı:",
        (Lang::En, CtlLearned) => "Key recognised and assigned:",

        (Lang::De, CtlNoKey) => "Es wurde keine Taste gedrückt. Bitte noch einmal versuchen.",
        (Lang::Tr, CtlNoKey) => "Hiçbir tuşa basılmadı. Lütfen tekrar deneyin.",
        (Lang::En, CtlNoKey) => "No key was pressed. Please try again.",

        (Lang::De, CtlVolUp) => "Lauter",
        (Lang::Tr, CtlVolUp) => "Sesi aç",
        (Lang::En, CtlVolUp) => "Louder",

        (Lang::De, CtlVolDown) => "Leiser",
        (Lang::Tr, CtlVolDown) => "Sesi kıs",
        (Lang::En, CtlVolDown) => "Quieter",

        (Lang::De, CtlMute) => "Ton aus/an",
        (Lang::Tr, CtlMute) => "Sessiz",
        (Lang::En, CtlMute) => "Mute",

        (Lang::De, CtlChUp) => "Nächster Sender",
        (Lang::Tr, CtlChUp) => "Sonraki kanal",
        (Lang::En, CtlChUp) => "Next channel",

        (Lang::De, CtlChDown) => "Vorheriger Sender",
        (Lang::Tr, CtlChDown) => "Önceki kanal",
        (Lang::En, CtlChDown) => "Previous channel",

        (Lang::De, CtlUp) => "Pfeil hoch",
        (Lang::Tr, CtlUp) => "Yukarı ok",
        (Lang::En, CtlUp) => "Arrow up",

        (Lang::De, CtlDown) => "Pfeil runter",
        (Lang::Tr, CtlDown) => "Aşağı ok",
        (Lang::En, CtlDown) => "Arrow down",

        (Lang::De, CtlLeft) => "Pfeil links",
        (Lang::Tr, CtlLeft) => "Sol ok",
        (Lang::En, CtlLeft) => "Arrow left",

        (Lang::De, CtlRight) => "Pfeil rechts",
        (Lang::Tr, CtlRight) => "Sağ ok",
        (Lang::En, CtlRight) => "Arrow right",

        (Lang::De, CtlOk) => "OK / Senderliste",
        (Lang::Tr, CtlOk) => "Tamam / kanal listesi",
        (Lang::En, CtlOk) => "OK / channel list",

        (Lang::De, CtlBack) => "Zurück",
        (Lang::Tr, CtlBack) => "Geri",
        (Lang::En, CtlBack) => "Back",

        (Lang::De, CtlDigit) => "Ziffer",
        (Lang::Tr, CtlDigit) => "Rakam",
        (Lang::En, CtlDigit) => "Digit",

        (Lang::De, TvTitle) => "Fernseher steuern",
        (Lang::Tr, TvTitle) => "Televizyonu yönet",
        (Lang::En, TvTitle) => "Control the TV",

        (Lang::De, TvIntro) => "Das Bild zeigt, was gerade auf dem Fernseher läuft. Die Tasten wirken wie die Fernbedienung.",
        (Lang::Tr, TvIntro) => "Görüntü, televizyonda şu an ne olduğunu gösterir. Tuşlar kumanda gibi çalışır.",
        (Lang::En, TvIntro) => "The picture shows what the TV is showing right now. The buttons work like the remote.",

        (Lang::De, TvPicture) => "Live-Bild des Fernsehers",
        (Lang::Tr, TvPicture) => "Televizyonun canlı görüntüsü",
        (Lang::En, TvPicture) => "Live picture of the TV",

        (Lang::De, TvPaused) => "Live-Bild pausiert – zum Fortsetzen tippen",
        (Lang::Tr, TvPaused) => "Canlı görüntü duraklatıldı – devam etmek için dokunun",
        (Lang::En, TvPaused) => "Live picture paused – tap to continue",

        (Lang::De, TvOffline) => "Der Fernseher antwortet gerade nicht. Es wird weiter versucht.",
        (Lang::Tr, TvOffline) => "Televizyon şu an yanıt vermiyor. Tekrar deneniyor.",
        (Lang::En, TvOffline) => "The TV is not answering right now. Still trying.",

        (Lang::De, TvVolume) => "Lautstärke",
        (Lang::Tr, TvVolume) => "Ses",
        (Lang::En, TvVolume) => "Volume",

        (Lang::De, TvChannel) => "Sender",
        (Lang::Tr, TvChannel) => "Kanal",
        (Lang::En, TvChannel) => "Channel",

        (Lang::De, TvKeys) => "Tastatur: Pfeiltasten, Enter = OK, Esc = Zurück, Bild ↑/↓ = Sender, + und − = Lautstärke, M = Ton aus/an, 0–9 = Sendernummer.",
        (Lang::Tr, TvKeys) => "Klavye: ok tuşları, Enter = Tamam, Esc = Geri, Page ↑/↓ = kanal, + ve − = ses, M = ses kapat/aç, 0–9 = kanal numarası.",
        (Lang::En, TvKeys) => "Keyboard: arrow keys, Enter = OK, Esc = back, Page ↑/↓ = channel, + and − = volume, M = mute, 0–9 = channel number.",

        (Lang::De, OrderSaved) => "Reihenfolge gespeichert. Mit „Auf den Fernseher bringen“ wird sie übernommen.",
        (Lang::Tr, OrderSaved) => "Sıra kaydedildi. „Televizyona gönder“ ile uygulanır.",
        (Lang::En, OrderSaved) => "Order saved. “Send to TV” applies it.",

        (Lang::De, FilmsInOrder) => "Filme in Sendereihenfolge",
        (Lang::Tr, FilmsInOrder) => "Yayın sırasına göre filmler",
        (Lang::En, FilmsInOrder) => "Films in broadcast order",

        (Lang::De, MoveUp) => "Nach oben",
        (Lang::Tr, MoveUp) => "Yukarı",
        (Lang::En, MoveUp) => "Move up",

        (Lang::De, MoveDown) => "Nach unten",
        (Lang::Tr, MoveDown) => "Aşağı",
        (Lang::En, MoveDown) => "Move down",

        (Lang::De, DropTitle) => "Filme hierher ziehen",
        (Lang::Tr, DropTitle) => "Filmleri buraya sürükleyin",
        (Lang::En, DropTitle) => "Drag films here",

        (Lang::De, DropOr) => "oder tippen, um Filme auszuwählen",
        (Lang::Tr, DropOr) => "veya film seçmek için dokunun",
        (Lang::En, DropOr) => "or tap to choose films",

        (Lang::De, PickFolder) => "Ganzen Ordner auswählen",
        (Lang::Tr, PickFolder) => "Bütün klasörü seç",
        (Lang::En, PickFolder) => "Choose a whole folder",

        (Lang::De, FreeSpace) => "Frei für Filme:",
        (Lang::Tr, FreeSpace) => "Filmler için boş alan:",
        (Lang::En, FreeSpace) => "Free for films:",

        (Lang::De, Of) => "von",
        (Lang::Tr, Of) => "/",
        (Lang::En, Of) => "of",

        (Lang::De, UploadWaiting) => "wartet",
        (Lang::Tr, UploadWaiting) => "bekliyor",
        (Lang::En, UploadWaiting) => "waiting",

        (Lang::De, UploadDoneOne) => "fertig",
        (Lang::Tr, UploadDoneOne) => "tamam",
        (Lang::En, UploadDoneOne) => "done",

        (Lang::De, UploadSkipped) => "übersprungen – keine Videodatei",
        (Lang::Tr, UploadSkipped) => "atlandı – video dosyası değil",
        (Lang::En, UploadSkipped) => "skipped – not a video file",

        (Lang::De, UploadAllDone) => "Alle Filme sind hochgeladen. Sie werden jetzt auf den Fernseher gebracht …",
        (Lang::Tr, UploadAllDone) => "Tüm filmler yüklendi. Şimdi televizyona gönderiliyor …",
        (Lang::En, UploadAllDone) => "All films are uploaded. They are now being sent to the TV …",

        (Lang::De, EditChannel) => "Sender bearbeiten",
        (Lang::Tr, EditChannel) => "Kanalı düzenle",
        (Lang::En, EditChannel) => "Edit channel",

        (Lang::De, FilmCount) => "Filme",
        (Lang::Tr, FilmCount) => "film",
        (Lang::En, FilmCount) => "films",

        (Lang::De, BackupTitle) => "Sicherung",
        (Lang::Tr, BackupTitle) => "Yedek",
        (Lang::En, BackupTitle) => "Backup",

        (Lang::De, BackupHint) => "Enthält Sprache, eigene Sender, die Adresse der Senderliste (IPTV), Tasten und Lautstärke sowie die Router-Einstellung. Nicht enthalten: Passwort und Zugänge für unterwegs. Die Datei enthält die IPTV-Adresse Ihres Anbieters – bitte privat aufbewahren.",
        (Lang::Tr, BackupHint) => "Dil, kendi kanallar, kanal listesi adresi (IPTV), tuşlar ve ses ile router ayarını içerir. Şifre ve dışarıdan erişimler dahil değildir. Dosya IPTV adresinizi içerir – lütfen gizli saklayın.",
        (Lang::En, BackupHint) => "Contains language, own channels, the channel list address (IPTV), keys and volume and the router setting. Not included: password and access from outside. The file holds your IPTV address – keep it private.",

        (Lang::De, BackupWithFilms) => "Mit Filmen",
        (Lang::Tr, BackupWithFilms) => "Filmlerle birlikte",
        (Lang::En, BackupWithFilms) => "With films",

        (Lang::De, BackupDownload) => "Sicherung herunterladen",
        (Lang::Tr, BackupDownload) => "Yedeği indir",
        (Lang::En, BackupDownload) => "Download backup",

        (Lang::De, RestoreTitle) => "Sicherung einspielen",
        (Lang::Tr, RestoreTitle) => "Yedeği geri yükle",
        (Lang::En, RestoreTitle) => "Restore a backup",

        (Lang::De, RestoreHint) => "Eine Sicherungsdatei (.tar) von Dede TV wählen. Vor dem Übernehmen sehen Sie, was sich ändert.",
        (Lang::Tr, RestoreHint) => "Dede TV yedek dosyasını (.tar) seçin. Uygulamadan önce neyin değişeceğini görürsünüz.",
        (Lang::En, RestoreHint) => "Choose a Dede TV backup file (.tar). Before anything changes you see what will change.",

        (Lang::De, RestoreUpload) => "Sicherung prüfen",
        (Lang::Tr, RestoreUpload) => "Yedeği kontrol et",
        (Lang::En, RestoreUpload) => "Check backup",

        (Lang::De, RestoreBad) => "Das ist keine gültige Sicherung von Dede TV.",
        (Lang::Tr, RestoreBad) => "Bu geçerli bir Dede TV yedeği değil.",
        (Lang::En, RestoreBad) => "This is not a valid Dede TV backup.",

        (Lang::De, RestorePreview) => "Das wird übernommen",
        (Lang::Tr, RestorePreview) => "Bunlar uygulanacak",
        (Lang::En, RestorePreview) => "This will be restored",

        (Lang::De, RestoreReplaces) => "Die jetzigen Einstellungen werden ersetzt. Vorhandene Filme bleiben erhalten; Filme aus der Sicherung kommen dazu.",
        (Lang::Tr, RestoreReplaces) => "Mevcut ayarlar değiştirilecek. Mevcut filmler kalır; yedekteki filmler eklenir.",
        (Lang::En, RestoreReplaces) => "The current settings are replaced. Existing films stay; films from the backup are added.",

        (Lang::De, RestoreApply) => "Jetzt übernehmen",
        (Lang::Tr, RestoreApply) => "Şimdi uygula",
        (Lang::En, RestoreApply) => "Restore now",

        (Lang::De, RestoreCancel) => "Abbrechen",
        (Lang::Tr, RestoreCancel) => "İptal",
        (Lang::En, RestoreCancel) => "Cancel",

        (Lang::De, RestoreLanguage) => "Sprache",
        (Lang::Tr, RestoreLanguage) => "Dil",
        (Lang::En, RestoreLanguage) => "Language",

        (Lang::De, RestoreChannels) => "Eigene Sender",
        (Lang::Tr, RestoreChannels) => "Kendi kanallar",
        (Lang::En, RestoreChannels) => "Own channels",

        (Lang::De, RestoreIptv) => "Senderliste (IPTV)",
        (Lang::Tr, RestoreIptv) => "Kanal listesi (IPTV)",
        (Lang::En, RestoreIptv) => "Channel list (IPTV)",

        (Lang::De, RestoreKeys) => "Tasten der Fernbedienung",
        (Lang::Tr, RestoreKeys) => "Kumanda tuşları",
        (Lang::En, RestoreKeys) => "Remote keys",

        (Lang::De, RestoreVolume) => "Lautstärke (Start / höchste)",
        (Lang::Tr, RestoreVolume) => "Ses (başlangıç / en yüksek)",
        (Lang::En, RestoreVolume) => "Volume (start / maximum)",

        (Lang::De, RestoreRouter) => "Router",
        (Lang::Tr, RestoreRouter) => "Router",
        (Lang::En, RestoreRouter) => "Router",

        (Lang::De, RestoreNone) => "nicht in der Sicherung",
        (Lang::Tr, RestoreNone) => "yedekte yok",
        (Lang::En, RestoreNone) => "not in the backup",

        (Lang::De, RestoreNeedsInstall) => "Mit Filmen geht das erst nach der Installation auf eine Festplatte. Bitte eine Sicherung ohne Filme verwenden.",
        (Lang::Tr, RestoreNeedsInstall) => "Filmlerle birlikte ancak diske kurulumdan sonra olur. Lütfen filmsiz bir yedek kullanın.",
        (Lang::En, RestoreNeedsInstall) => "With films this only works after installing to a disk. Please use a backup without films.",

        (Lang::De, DevTitle) => "Entwicklermodus",
        (Lang::Tr, DevTitle) => "Geliştirici modu",
        (Lang::En, DevTitle) => "Developer mode",

        (Lang::De, DevHint) => "Nur für Hilfe am Gerät: schaltet einen SSH-Zugang mit einem einmaligen Schlüssel ein, nur aus dem Heimnetz, über WireGuard und Tailscale. Er schaltet sich nach 8 Stunden von selbst aus.",
        (Lang::Tr, DevHint) => "Yalnızca cihazda yardım için: tek seferlik bir anahtarla SSH erişimini açar, yalnızca ev ağından, WireGuard ve Tailscale üzerinden. 8 saat sonra kendiliğinden kapanır.",
        (Lang::En, DevHint) => "Only for help on the device: switches on SSH access with a one-time key, only from the home network, over WireGuard and Tailscale. It switches itself off after 8 hours.",

        (Lang::De, DevPassword) => "Passwort zur Bestätigung",
        (Lang::Tr, DevPassword) => "Onay için şifre",
        (Lang::En, DevPassword) => "Password to confirm",

        (Lang::De, DevOn) => "Entwicklermodus einschalten",
        (Lang::Tr, DevOn) => "Geliştirici modunu aç",
        (Lang::En, DevOn) => "Switch developer mode on",

        (Lang::De, DevOff) => "Entwicklermodus ausschalten",
        (Lang::Tr, DevOff) => "Geliştirici modunu kapat",
        (Lang::En, DevOff) => "Switch developer mode off",

        (Lang::De, DevActive) => "Entwicklermodus aktiv – schaltet sich aus in",
        (Lang::Tr, DevActive) => "Geliştirici modu açık – kapanmasına kalan",
        (Lang::En, DevActive) => "Developer mode on – switches off in",

        (Lang::De, DevSsh) => "Anmelden mit:",
        (Lang::Tr, DevSsh) => "Giriş:",
        (Lang::En, DevSsh) => "Sign in with:",

        (Lang::De, DevKeyTitle) => "Schlüssel für SSH",
        (Lang::Tr, DevKeyTitle) => "SSH anahtarı",
        (Lang::En, DevKeyTitle) => "Key for SSH",

        (Lang::De, DevKeyHint) => "Der Schlüssel kann nur einmal heruntergeladen werden, danach ist er vom Gerät gelöscht. Gut aufbewahren; beim nächsten Einschalten gibt es einen neuen. Vor dem ersten Anmelden: chmod 600 dede-tv-dev.key",
        (Lang::Tr, DevKeyHint) => "Anahtar yalnızca bir kez indirilebilir, sonra cihazdan silinir. İyi saklayın; bir sonraki açılışta yeni bir anahtar verilir. İlk girişten önce: chmod 600 dede-tv-dev.key",
        (Lang::En, DevKeyHint) => "The key can be downloaded only once, then it is deleted from the device. Keep it safe; switching on again makes a new one. Before the first sign-in: chmod 600 dede-tv-dev.key",

        (Lang::De, DevKeyDownload) => "Schlüssel herunterladen",
        (Lang::Tr, DevKeyDownload) => "Anahtarı indir",
        (Lang::En, DevKeyDownload) => "Download the key",

        (Lang::De, DevKeyGone) => "Der Schlüssel wurde schon heruntergeladen oder der Entwicklermodus ist aus.",
        (Lang::Tr, DevKeyGone) => "Anahtar zaten indirildi veya geliştirici modu kapalı.",
        (Lang::En, DevKeyGone) => "The key was already downloaded or developer mode is off.",

        (Lang::De, DevOnDone) => "Der Entwicklermodus ist eingeschaltet.",
        (Lang::Tr, DevOnDone) => "Geliştirici modu açıldı.",
        (Lang::En, DevOnDone) => "Developer mode is on.",

        (Lang::De, AudioTitle) => "Tonausgabe",
        (Lang::Tr, AudioTitle) => "Ses çıkışı",
        (Lang::En, AudioTitle) => "Sound output",

        (Lang::De, AudioHint) => "Wo der Ton zu hören ist. Wird der Fernseher aus- und wieder eingeschaltet, kommt der Ton von selbst wieder dorthin. Nach dem Speichern prüft der Testton die Wahl.",
        (Lang::Tr, AudioHint) => "Sesin nereden duyulacağı. Televizyon kapatılıp açıldığında ses kendiliğinden oraya döner. Kaydettikten sonra test sesiyle seçimi kontrol edin.",
        (Lang::En, AudioHint) => "Where the sound is heard. When the TV is switched off and on again, the sound returns there by itself. After saving, the test tone checks the choice.",

        (Lang::De, AudioAuto) => "Automatisch: der Fernseher, sobald er angeschlossen ist",
        (Lang::Tr, AudioAuto) => "Otomatik: bağlandığı anda televizyon",
        (Lang::En, AudioAuto) => "Automatic: the TV as soon as it is connected",

        (Lang::De, AudioInternal) => "Eingebauter Lautsprecher",
        (Lang::Tr, AudioInternal) => "Dahili hoparlör",
        (Lang::En, AudioInternal) => "Built-in speaker",

        (Lang::De, AudioTv) => "Fernseher",
        (Lang::Tr, AudioTv) => "Televizyon",
        (Lang::En, AudioTv) => "TV",

        (Lang::De, AudioOutput) => "Ausgang",
        (Lang::Tr, AudioOutput) => "Çıkış",
        (Lang::En, AudioOutput) => "Output",

        (Lang::De, AudioNotConnected) => "nichts angeschlossen",
        (Lang::Tr, AudioNotConnected) => "bağlı değil",
        (Lang::En, AudioNotConnected) => "nothing connected",

        (Lang::De, AudioTest) => "Testton abspielen",
        (Lang::Tr, AudioTest) => "Test sesi çal",
        (Lang::En, AudioTest) => "Play test tone",

        (Lang::De, AudioTestPlayed) => "Der Testton ist gleich zu hören.",
        (Lang::Tr, AudioTestPlayed) => "Test sesi birazdan duyulacak.",
        (Lang::En, AudioTestPlayed) => "The test tone will be heard in a moment.",

        (Lang::De, PrayerTitle) => "Gebetszeiten",
        (Lang::Tr, PrayerTitle) => "Namaz vakitleri",
        (Lang::En, PrayerTitle) => "Prayer times",

        (Lang::De, PrayerIntro) => "Der Fernseher zeigt oben rechts Uhrzeit, Datum und die aktuelle Gebetszeit. Zu den gewählten Gebeten hält er den Sender an, spielt den Ezan und schaltet danach zurück. Die Zeiten kommen von Diyanet (ezanvakti.emushaf.net) und werden für einen Monat gespeichert, falls das Internet fehlt.",
        (Lang::Tr, PrayerIntro) => "Televizyon sağ üstte saati, tarihi ve şu anki namaz vaktini gösterir. Seçilen vakitlerde kanalı durdurur, ezanı okur ve ardından kanala geri döner. Vakitler Diyanet'ten (ezanvakti.emushaf.net) alınır ve internet olmasa da bir ay saklanır.",
        (Lang::En, PrayerIntro) => "The TV shows the time, date and current prayer time top right. At the chosen prayers it stops the channel, plays the Ezan and then goes back. The times come from Diyanet (ezanvakti.emushaf.net) and are kept for a month in case the internet is gone.",

        (Lang::De, PrayerPlace) => "Ort",
        (Lang::Tr, PrayerPlace) => "Konum",
        (Lang::En, PrayerPlace) => "Place",

        (Lang::De, PrayerNoPlace) => "Noch kein Ort gewählt.",
        (Lang::Tr, PrayerNoPlace) => "Henüz konum seçilmedi.",
        (Lang::En, PrayerNoPlace) => "No place chosen yet.",

        (Lang::De, PrayerPlaceNumber) => "Ort Nr.",
        (Lang::Tr, PrayerPlaceNumber) => "Konum no.",
        (Lang::En, PrayerPlaceNumber) => "Place no.",

        (Lang::De, PrayerUntil) => "Zeiten gespeichert bis",
        (Lang::Tr, PrayerUntil) => "Vakitler kayıtlı:",
        (Lang::En, PrayerUntil) => "Times stored until",

        (Lang::De, PrayerNoTimes) => "Noch keine Zeiten – der Fernseher holt sie gleich (Internet nötig). Stimmt die Orts-ID?",
        (Lang::Tr, PrayerNoTimes) => "Henüz vakit yok – televizyon birazdan alacak (internet gerekli). Konum numarası doğru mu?",
        (Lang::En, PrayerNoTimes) => "No times yet – the TV fetches them shortly (needs internet). Is the place id right?",

        (Lang::De, PrayerId) => "Orts-ID (Diyanet)",
        (Lang::Tr, PrayerId) => "Konum numarası (Diyanet)",
        (Lang::En, PrayerId) => "Place id (Diyanet)",

        (Lang::De, PrayerIdHint) => "Zum Beispiel 11007 für Duisburg. Oder unten Land, Bundesland und Ort wählen. Leer lassen schaltet die Gebetszeiten ab.",
        (Lang::Tr, PrayerIdHint) => "Örneğin Duisburg için 11007. Ya da aşağıdan ülke, eyalet ve yeri seçin. Boş bırakılırsa namaz vakitleri kapanır.",
        (Lang::En, PrayerIdHint) => "For example 11007 for Duisburg. Or choose country, state and place below. Leave empty to switch prayer times off.",

        (Lang::De, PrayerEzanAt) => "Ezan bei",
        (Lang::Tr, PrayerEzanAt) => "Ezan okunacak vakitler",
        (Lang::En, PrayerEzanAt) => "Ezan at",

        (Lang::De, PrayerChoose) => "Ort auswählen",
        (Lang::Tr, PrayerChoose) => "Konum seç",
        (Lang::En, PrayerChoose) => "Choose a place",

        (Lang::De, PrayerCountry) => "Land",
        (Lang::Tr, PrayerCountry) => "Ülke",
        (Lang::En, PrayerCountry) => "Country",

        (Lang::De, PrayerState) => "Bundesland / Provinz",
        (Lang::Tr, PrayerState) => "Eyalet / il",
        (Lang::En, PrayerState) => "State / province",

        (Lang::De, PrayerDistrict) => "Ort",
        (Lang::Tr, PrayerDistrict) => "Yer",
        (Lang::En, PrayerDistrict) => "Place",

        (Lang::De, PrayerNext) => "Weiter",
        (Lang::Tr, PrayerNext) => "Devam",
        (Lang::En, PrayerNext) => "Next",

        (Lang::De, PrayerTake) => "Diesen Ort übernehmen",
        (Lang::Tr, PrayerTake) => "Bu konumu kullan",
        (Lang::En, PrayerTake) => "Use this place",

        (Lang::De, PrayerListMissing) => "Die Liste kommt gerade nicht (Internet?). Bitte die Seite gleich neu laden.",
        (Lang::Tr, PrayerListMissing) => "Liste şu an gelmiyor (internet?). Lütfen sayfayı birazdan yenileyin.",
        (Lang::En, PrayerListMissing) => "The list is not coming right now (internet?). Please reload the page shortly.",

        (Lang::De, PrayerFile) => "Ezan-Datei",
        (Lang::Tr, PrayerFile) => "Ezan dosyası",
        (Lang::En, PrayerFile) => "Ezan file",

        (Lang::De, PrayerEzanStored) => "Gespeichert",
        (Lang::Tr, PrayerEzanStored) => "Kayıtlı",
        (Lang::En, PrayerEzanStored) => "Stored",

        (Lang::De, PrayerEzanMissing) => "Noch keine Datei – ohne sie gibt es keinen Ezan.",
        (Lang::Tr, PrayerEzanMissing) => "Henüz dosya yok – dosya olmadan ezan okunmaz.",
        (Lang::En, PrayerEzanMissing) => "No file yet – without it there is no Ezan.",

        (Lang::De, PrayerUpload) => "MP3 hochladen",
        (Lang::Tr, PrayerUpload) => "MP3 yükle",
        (Lang::En, PrayerUpload) => "Upload MP3",

        (Lang::De, PrayerTest) => "Auf dem Fernseher probehören",
        (Lang::Tr, PrayerTest) => "Televizyonda dinle",
        (Lang::En, PrayerTest) => "Play on the TV",

        (Lang::De, PrayerTestPlayed) => "Der Ezan läuft gleich auf dem Fernseher.",
        (Lang::Tr, PrayerTestPlayed) => "Ezan birazdan televizyonda okunacak.",
        (Lang::En, PrayerTestPlayed) => "The Ezan plays on the TV in a moment.",

        (Lang::De, PrayerEzanSaved) => "Ezan-Datei gespeichert.",
        (Lang::Tr, PrayerEzanSaved) => "Ezan dosyası kaydedildi.",
        (Lang::En, PrayerEzanSaved) => "Ezan file saved.",

        (Lang::De, PrayerEzanBad) => "Das war keine MP3-Datei oder sie ist größer als 20 MB.",
        (Lang::Tr, PrayerEzanBad) => "Bu bir MP3 dosyası değil ya da 20 MB'tan büyük.",
        (Lang::En, PrayerEzanBad) => "That was not an MP3 file or it is larger than 20 MB.",

        (Lang::De, PrayerPlaceInvalid) => "Die Orts-ID besteht nur aus Ziffern (höchstens 6).",
        (Lang::Tr, PrayerPlaceInvalid) => "Konum numarası yalnızca rakamlardan oluşur (en fazla 6).",
        (Lang::En, PrayerPlaceInvalid) => "The place id has digits only (at most 6).",

        (Lang::De, CamTitle) => "Kameras",
        (Lang::Tr, CamTitle) => "Kameralar",
        (Lang::En, CamTitle) => "Cameras",

        (Lang::De, CamIntro) => "Sichert die Aufnahmen der Tapo-Kameras (C210, C220) von der Speicherkarte in eure Nextcloud, bevor die Kamera sie überschreibt. Sobald weniger als 15 % der Karte frei sind, holt der Fernseher die ältesten Aufnahmen ab. Er puffert pro Kamera höchstens 15 % der Kartengröße und lädt hoch, sobald der Puffer voll ist, die Karte wieder 30 % frei hat oder eine Aufnahme einen Tag alt ist.",
        (Lang::Tr, CamIntro) => "Tapo kameraların (C210, C220) hafıza kartındaki kayıtları, kamera üzerine yazmadan önce Nextcloud'unuza yedekler. Kartın %15'inden azı boş kaldığında televizyon en eski kayıtları alır. Her kamera için en fazla kart boyutunun %15'ini tutar ve tampon dolduğunda, kartta yeniden %30 boş yer olduğunda ya da bir kayıt bir günlük olduğunda yükler.",
        (Lang::En, CamIntro) => "Backs up the Tapo cameras' (C210, C220) SD-card recordings to your Nextcloud before the camera overwrites them. Once less than 15 % of the card is free, the TV fetches the oldest recordings. It buffers at most 15 % of the card's size per camera and uploads when the buffer is full, the card has 30 % free again or a recording is a day old.",

        (Lang::De, CamDeleteHint) => "Erst wenn eine Aufnahme sicher in der Nextcloud liegt, löscht der Fernseher sie auf der Kamera – sofern die Kamera das kann (C210 ab Firmware 1.4.1, C220 ab 1.3.1). Sonst überschreibt die Kamera ihre ältesten Aufnahmen wie gewohnt selbst.",
        (Lang::Tr, CamDeleteHint) => "Bir kayıt Nextcloud'a güvenle yüklendikten sonra televizyon onu kamerada siler – kamera bunu destekliyorsa (C210 yazılım 1.4.1, C220 1.3.1 ve sonrası). Aksi halde kamera en eski kayıtların üzerine her zamanki gibi kendisi yazar.",
        (Lang::En, CamDeleteHint) => "Once a recording is safely in Nextcloud, the TV deletes it on the camera if the camera supports that (C210 from firmware 1.4.1, C220 from 1.3.1). Otherwise the camera overwrites its oldest recordings itself as usual.",

        (Lang::De, CamEnabled) => "Kameramodul einschalten",
        (Lang::Tr, CamEnabled) => "Kamera modülünü aç",
        (Lang::En, CamEnabled) => "Switch the camera module on",

        (Lang::De, CamNextcloud) => "Nextcloud",
        (Lang::Tr, CamNextcloud) => "Nextcloud",
        (Lang::En, CamNextcloud) => "Nextcloud",

        (Lang::De, CamUrl) => "Adresse (https://…)",
        (Lang::Tr, CamUrl) => "Adres (https://…)",
        (Lang::En, CamUrl) => "Address (https://…)",

        (Lang::De, CamUser) => "Benutzername",
        (Lang::Tr, CamUser) => "Kullanıcı adı",
        (Lang::En, CamUser) => "User name",

        (Lang::De, CamAppPassword) => "App-Passwort (Nextcloud → Einstellungen → Sicherheit)",
        (Lang::Tr, CamAppPassword) => "Uygulama şifresi (Nextcloud → Ayarlar → Güvenlik)",
        (Lang::En, CamAppPassword) => "App password (Nextcloud → Settings → Security)",

        (Lang::De, CamFolder) => "Ordner",
        (Lang::Tr, CamFolder) => "Klasör",
        (Lang::En, CamFolder) => "Folder",

        (Lang::De, CamKeep) => "Leer lassen, um das gespeicherte Passwort zu behalten.",
        (Lang::Tr, CamKeep) => "Kayıtlı şifreyi korumak için boş bırakın.",
        (Lang::En, CamKeep) => "Leave empty to keep the stored password.",

        (Lang::De, CamName) => "Name",
        (Lang::Tr, CamName) => "Ad",
        (Lang::En, CamName) => "Name",

        (Lang::De, CamHost) => "IP-Adresse der Kamera",
        (Lang::Tr, CamHost) => "Kameranın IP adresi",
        (Lang::En, CamHost) => "Camera's IP address",

        (Lang::De, CamPassword) => "Passwort des TP-Link-Kontos",
        (Lang::Tr, CamPassword) => "TP-Link hesabının şifresi",
        (Lang::En, CamPassword) => "TP-Link account password",

        (Lang::De, CamRowHint) => "Zum Entfernen den Namen leeren.",
        (Lang::Tr, CamRowHint) => "Kaldırmak için adı silin.",
        (Lang::En, CamRowHint) => "Clear the name to remove a camera.",

        (Lang::De, CamInvalid) => "Bitte Namen, Adressen und die Nextcloud-Adresse (https://…) prüfen.",
        (Lang::Tr, CamInvalid) => "Lütfen adları, adresleri ve Nextcloud adresini (https://…) kontrol edin.",
        (Lang::En, CamInvalid) => "Please check the names, addresses and the Nextcloud address (https://…).",

        (Lang::De, CamStatus) => "Zustand",
        (Lang::Tr, CamStatus) => "Durum",
        (Lang::En, CamStatus) => "Status",

        (Lang::De, CamNoStatus) => "Noch kein Bericht. Der Dienst prüft die Kameras alle fünf Minuten.",
        (Lang::Tr, CamNoStatus) => "Henüz rapor yok. Servis kameraları beş dakikada bir kontrol eder.",
        (Lang::En, CamNoStatus) => "No report yet. The service checks the cameras every five minutes.",

        (Lang::De, CamCard) => "Karte frei:",
        (Lang::Tr, CamCard) => "Kartta boş:",
        (Lang::En, CamCard) => "Card free:",

        (Lang::De, CamBuffer) => "Puffer:",
        (Lang::Tr, CamBuffer) => "Tampon:",
        (Lang::En, CamBuffer) => "Buffer:",

        (Lang::De, CamWaiting) => "warten auf Hochladen:",
        (Lang::Tr, CamWaiting) => "yüklenmeyi bekleyen:",
        (Lang::En, CamWaiting) => "waiting for upload:",

        (Lang::De, CamErrSd) => "Speicherkarte nicht lesbar",
        (Lang::Tr, CamErrSd) => "Hafıza kartı okunamıyor",
        (Lang::En, CamErrSd) => "SD card not readable",

        (Lang::De, CamErrCamera) => "Kamera nicht erreichbar oder Passwort falsch",
        (Lang::Tr, CamErrCamera) => "Kameraya ulaşılamıyor ya da şifre yanlış",
        (Lang::En, CamErrCamera) => "Camera not reachable or wrong password",

        (Lang::De, CamErrFetch) => "Aufnahme ließ sich nicht abholen",
        (Lang::Tr, CamErrFetch) => "Kayıt alınamadı",
        (Lang::En, CamErrFetch) => "A recording could not be fetched",

        (Lang::De, CamErrUpload) => "Hochladen zur Nextcloud gescheitert",
        (Lang::Tr, CamErrUpload) => "Nextcloud'a yükleme başarısız",
        (Lang::En, CamErrUpload) => "Upload to Nextcloud failed",
        (Lang::De, CamErrDelete) => "Löschen auf der Kamera gescheitert, nächster Versuch in fünf Minuten",
        (Lang::Tr, CamErrDelete) => "Kamerada silme başarısız, beş dakika sonra yeniden denenecek",
        (Lang::En, CamErrDelete) => "Deleting on the camera failed, next try in five minutes",

        (Lang::De, CamFull) => "Puffer voll",
        (Lang::Tr, CamFull) => "Tampon dolu",
        (Lang::En, CamFull) => "Buffer full",

        (Lang::De, CamRecordings) => "Aufnahmen auf diesem Gerät",
        (Lang::Tr, CamRecordings) => "Bu cihazdaki kayıtlar",
        (Lang::En, CamRecordings) => "Recordings on this device",

        (Lang::De, CamNoRecordings) => "Keine Aufnahmen gepuffert.",
        (Lang::Tr, CamNoRecordings) => "Tamponda kayıt yok.",
        (Lang::En, CamNoRecordings) => "No recordings buffered.",

        (Lang::De, CamAsked) => "abgerufen",
        (Lang::Tr, CamAsked) => "istenen",
        (Lang::En, CamAsked) => "fetched",

        (Lang::De, CamFetch) => "Aufnahme direkt von der Kamera holen",
        (Lang::Tr, CamFetch) => "Kaydı doğrudan kameradan al",
        (Lang::En, CamFetch) => "Fetch a recording from the camera",

        (Lang::De, CamFetchHint) => "Der Fernseher holt den Abschnitt in den nächsten Sekunden ab; er liegt dann einen Tag lang hier zum Herunterladen bereit.",
        (Lang::Tr, CamFetchHint) => "Televizyon bu bölümü birkaç saniye içinde alır; bir gün boyunca burada indirilmeye hazır olur.",
        (Lang::En, CamFetchHint) => "The TV fetches the section within seconds; it stays here for download for a day.",

        (Lang::De, CamDate) => "Tag",
        (Lang::Tr, CamDate) => "Gün",
        (Lang::En, CamDate) => "Day",

        (Lang::De, CamFrom) => "Ab (Uhrzeit)",
        (Lang::Tr, CamFrom) => "Başlangıç (saat)",
        (Lang::En, CamFrom) => "From (time)",

        (Lang::De, CamMinutes) => "Minuten",
        (Lang::Tr, CamMinutes) => "Dakika",
        (Lang::En, CamMinutes) => "Minutes",

        (Lang::De, CamFetchQueued) => "Wird von der Kamera geholt; die Seite gleich neu laden.",
        (Lang::Tr, CamFetchQueued) => "Kameradan alınıyor; sayfayı birazdan yenileyin.",
        (Lang::En, CamFetchQueued) => "Being fetched from the camera; reload the page shortly.",

        (Lang::De, CamFetchInvalid) => "Bitte Kamera, Tag, Uhrzeit und 1–180 Minuten angeben.",
        (Lang::Tr, CamFetchInvalid) => "Lütfen kamera, gün, saat ve 1–180 dakika girin.",
        (Lang::En, CamFetchInvalid) => "Please give camera, day, time and 1–180 minutes.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_from_config() {
        let dir = std::env::temp_dir().join(format!("dede-i18n-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("ui.conf");
        assert_eq!(Lang::from_config(&file), Lang::De);
        std::fs::write(&file, "# Sprache\nLANGUAGE=tr\n").unwrap();
        assert_eq!(Lang::from_config(&file), Lang::Tr);
        std::fs::write(&file, "LANGUAGE=xx\n").unwrap();
        assert_eq!(Lang::from_config(&file), Lang::De);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_text_differs_per_language_where_translated() {
        assert_ne!(t(Lang::De, Text::LogIn), t(Lang::Tr, Text::LogIn));
        assert_ne!(t(Lang::Tr, Text::LogIn), t(Lang::En, Text::LogIn));
    }
}
