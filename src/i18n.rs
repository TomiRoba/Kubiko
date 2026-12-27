//! All user-visible text. One row per language, fields in the order of `Text`.
//! Only Latin and Cyrillic scripts: the renderer does no complex text shaping.

pub struct Text {
    pub code: &'static str,
    pub name: &'static str,
    pub play: &'static str,
    pub resume: &'static str,
    pub new_game: &'static str,
    pub settings: &'static str,
    pub language: &'static str,
    pub music: &'static str,
    pub sounds: &'static str,
    pub vibration: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub score: &'static str,
    pub best: &'static str,
    pub combo: &'static str,
    pub perfect: &'static str,
    pub done: &'static str,
    pub hint: &'static str,
    pub theme: &'static str,
    pub version: &'static str,
    pub whats_new: &'static str,
    pub update_out: &'static str,
    pub update: &'static str,
    pub later: &'static str,
    pub loading: &'static str,
    pub update_failed: &'static str,
    pub look_for_updates: &'static str,
    pub undo: &'static str,
    pub no_moves: &'static str,
    pub wipe: &'static str,
    pub salute: &'static str,
    pub salute_hint: &'static str,
    pub bomb_hint: &'static str,
    pub town_hint: &'static str,
}

macro_rules! lang {
    ($($v:expr),+ $(,)?) => {{
        let [code, name, play, resume, new_game, settings, language, music, sounds,
             vibration, on, off, score, best, combo, perfect,
             done, hint, theme, version, whats_new, update_out, update,
             later, loading, update_failed, look_for_updates, undo, no_moves, wipe, salute, salute_hint, bomb_hint, town_hint] = [$($v),+];
        Text { code, name, play, resume, new_game, settings, language, music, sounds,
               vibration, on, off, score, best, combo, perfect,
               done, hint, theme, version, whats_new, update_out, update,
               later, loading, update_failed, look_for_updates, undo, no_moves, wipe, salute, salute_hint, bomb_hint, town_hint }
    }};
}

pub static LANGS: [Text; 14] = [
    lang!("en", "English", "Play", "Continue", "New game", "Settings", "Language", "Music", "Sounds", "Vibration",
        "On", "Off", "Score", "Best", "Combo", "Perfect!", "Done", "Drag a block onto the board", "Theme",
        "Version", "What’s new", "Update available", "Update", "Later", "Downloading…", "Update failed", "Check for updates",
        "Undo", "No moves left", "Total wipeout!", "Salute!", "The salute is ready: tap the star", "A line with the bomb wipes the board", "Clear lines and a town will grow here"),
    lang!("ru", "Русский", "Играть", "Продолжить", "Новая игра", "Настройки", "Язык", "Музыка", "Звуки", "Вибрация",
        "Вкл", "Выкл", "Счёт", "Рекорд", "Комбо", "Идеально!", "Готово", "Перетащите блок на поле", "Тема",
        "Версия", "Что нового", "Вышло обновление", "Обновить", "Позже", "Скачиваю…", "Не удалось обновить", "Искать обновления",
        "Отменить ход", "Ходов больше нет", "Полный снос!", "Салют!", "Салют готов: нажмите на звезду", "Ряд с бомбой сносит всё поле", "Очищайте ряды, и здесь вырастет городок"),
    lang!("uk", "Українська", "Грати", "Продовжити", "Нова гра", "Налаштування", "Мова", "Музика", "Звуки", "Вібрація",
        "Увімк", "Вимк", "Рахунок", "Рекорд", "Комбо", "Ідеально!", "Готово", "Перетягніть блок на поле", "Тема",
        "Версія", "Що нового", "Вийшло оновлення", "Оновити", "Пізніше", "Завантажую…", "Не вдалося оновити", "Шукати оновлення",
        "Скасувати хід", "Ходів більше немає", "Повний знос!", "Салют!", "Салют готовий: натисніть на зірку", "Ряд із бомбою зносить усе поле", "Очищуйте ряди, і тут виросте містечко"),
    lang!("kk", "Қазақша", "Ойнау", "Жалғастыру", "Жаңа ойын", "Баптаулар", "Тіл", "Музыка", "Дыбыстар", "Діріл",
        "Қосулы", "Өшік", "Ұпай", "Рекорд", "Комбо", "Тамаша!", "Дайын", "Блокты алаңға сүйреңіз", "Тақырып",
        "Нұсқа", "Не жаңалық", "Жаңарту шықты", "Жаңарту", "Кейін", "Жүктелуде…", "Жаңарту сәтсіз", "Жаңартуды іздеу",
        "Жүрісті қайтару", "Жүріс қалмады", "Бәрі тазарды!", "Салют!", "Салют дайын: жұлдызды басыңыз", "Бомбасы бар қатар алаңды тазартады", "Қатарларды тазартыңыз, мұнда қала өседі"),
    lang!("uz", "O‘zbekcha", "O‘ynash", "Davom etish", "Yangi o‘yin", "Sozlamalar", "Til", "Musiqa", "Tovushlar", "Tebranish",
        "Yoniq", "O‘chiq", "Hisob", "Rekord", "Kombo", "A’lo!", "Tayyor", "Blokni maydonga torting", "Mavzu",
        "Versiya", "Nima yangi", "Yangilanish chiqdi", "Yangilash", "Keyinroq", "Yuklanmoqda…", "Yangilab bo‘lmadi", "Yangilanishni izlash",
        "Yurishni qaytarish", "Yurish qolmadi", "Hammasi tozalandi!", "Salyut!", "Salyut tayyor: yulduzni bosing", "Bombali qator maydonni tozalaydi", "Qatorlarni tozalang, bu yerda shahar o‘sadi"),
    lang!("es", "Español", "Jugar", "Continuar", "Nueva partida", "Ajustes", "Idioma", "Música", "Sonidos", "Vibración",
        "Sí", "No", "Puntos", "Récord", "Combo", "¡Perfecto!", "Listo", "Arrastra un bloque al tablero", "Tema",
        "Versión", "Novedades", "Nueva versión", "Actualizar", "Más tarde", "Descargando…", "No se pudo actualizar", "Buscar novedades",
        "Deshacer", "No quedan jugadas", "¡Barrido total!", "¡Fuegos!", "Fuegos listos: toca la estrella", "Una línea con la bomba limpia el tablero", "Limpia líneas y aquí crecerá un pueblo"),
    lang!("pt", "Português", "Jogar", "Continuar", "Novo jogo", "Ajustes", "Idioma", "Música", "Sons", "Vibração",
        "Sim", "Não", "Pontos", "Recorde", "Combo", "Perfeito!", "Pronto", "Arraste um bloco ao tabuleiro", "Tema",
        "Versão", "Novidades", "Nova versão", "Atualizar", "Mais tarde", "Baixando…", "Falha ao atualizar", "Buscar atualizações",
        "Desfazer", "Sem jogadas", "Limpeza total!", "Fogos!", "Fogos prontos: toque na estrela", "Uma linha com a bomba limpa o tabuleiro", "Limpe linhas e uma vila crescerá aqui"),
    lang!("fr", "Français", "Jouer", "Continuer", "Nouvelle partie", "Réglages", "Langue", "Musique", "Sons", "Vibration",
        "Oui", "Non", "Score", "Record", "Combo", "Parfait !", "OK", "Glissez un bloc sur la grille", "Thème",
        "Version", "Nouveautés", "Mise à jour disponible", "Installer", "Plus tard", "Téléchargement…", "Échec de la mise à jour", "Chercher les mises à jour",
        "Annuler le coup", "Plus aucun coup", "Table rase !", "Feu d’artifice !", "Feu d’artifice prêt : touchez l’étoile", "Une ligne avec la bombe vide la grille", "Videz des lignes, une ville grandira ici"),
    lang!("de", "Deutsch", "Spielen", "Weiter", "Neues Spiel", "Einstellungen", "Sprache", "Musik", "Töne", "Vibration",
        "An", "Aus", "Punkte", "Rekord", "Kombo", "Perfekt!", "Fertig", "Ziehe einen Block aufs Feld", "Design",
        "Version", "Neuigkeiten", "Update verfügbar", "Aktualisieren", "Später", "Wird geladen…", "Update fehlgeschlagen", "Nach Updates suchen",
        "Zug zurück", "Keine Züge mehr", "Alles weg!", "Feuerwerk!", "Feuerwerk bereit: Stern antippen", "Eine Reihe mit Bombe leert das Feld", "Räume Reihen ab, hier wächst eine Stadt"),
    lang!("it", "Italiano", "Gioca", "Continua", "Nuova partita", "Impostazioni", "Lingua", "Musica", "Suoni", "Vibrazione",
        "Sì", "No", "Punti", "Record", "Combo", "Perfetto!", "Fatto", "Trascina un blocco sulla griglia", "Tema",
        "Versione", "Novità", "Aggiornamento disponibile", "Aggiorna", "Più tardi", "Scaricamento…", "Aggiornamento non riuscito", "Cerca aggiornamenti",
        "Annulla mossa", "Nessuna mossa", "Tabula rasa!", "Fuochi!", "Fuochi pronti: tocca la stella", "Una linea con la bomba svuota la griglia", "Libera linee e qui crescerà un paese"),
    lang!("pl", "Polski", "Graj", "Kontynuuj", "Nowa gra", "Ustawienia", "Język", "Muzyka", "Dźwięki", "Wibracje",
        "Wł.", "Wył.", "Wynik", "Rekord", "Kombo", "Idealnie!", "Gotowe", "Przeciągnij klocek na planszę", "Motyw",
        "Wersja", "Co nowego", "Dostępna aktualizacja", "Aktualizuj", "Później", "Pobieranie…", "Nie udało się zaktualizować", "Szukaj aktualizacji",
        "Cofnij ruch", "Brak ruchów", "Wszystko znika!", "Salut!", "Salut gotowy: dotknij gwiazdy", "Linia z bombą czyści całą planszę", "Czyść linie, a wyrośnie tu miasteczko"),
    lang!("tr", "Türkçe", "Oyna", "Devam et", "Yeni oyun", "Ayarlar", "Dil", "Müzik", "Sesler", "Titreşim",
        "Açık", "Kapalı", "Skor", "Rekor", "Kombo", "Mükemmel!", "Tamam", "Bir bloğu tahtaya sürükle", "Tema",
        "Sürüm", "Yenilikler", "Güncelleme var", "Güncelle", "Sonra", "İndiriliyor…", "Güncellenemedi", "Güncellemeleri ara",
        "Geri al", "Hamle kalmadı", "Hepsi silindi!", "Havai fişek!", "Havai fişek hazır: yıldıza dokun", "Bombalı sıra tüm tahtayı temizler", "Sıraları temizle, burada kasaba büyüsün"),
    lang!("nl", "Nederlands", "Spelen", "Doorgaan", "Nieuw spel", "Instellingen", "Taal", "Muziek", "Geluiden", "Trillen",
        "Aan", "Uit", "Score", "Record", "Combo", "Perfect!", "Klaar", "Sleep een blok naar het bord", "Thema",
        "Versie", "Wat is er nieuw", "Update beschikbaar", "Bijwerken", "Later", "Downloaden…", "Bijwerken mislukt", "Zoek naar updates",
        "Zet terug", "Geen zetten meer", "Alles weg!", "Vuurwerk!", "Vuurwerk klaar: tik op de ster", "Een rij met de bom veegt het bord leeg", "Maak rijen leeg en hier groeit een stadje"),
    lang!("id", "Indonesia", "Main", "Lanjutkan", "Game baru", "Pengaturan", "Bahasa", "Musik", "Suara", "Getar",
        "Aktif", "Mati", "Skor", "Terbaik", "Kombo", "Sempurna!", "Selesai", "Seret balok ke papan", "Tema",
        "Versi", "Yang baru", "Pembaruan tersedia", "Perbarui", "Nanti", "Mengunduh…", "Gagal memperbarui", "Cari pembaruan",
        "Urungkan", "Tidak ada langkah", "Bersih total!", "Kembang api!", "Kembang api siap: ketuk bintang", "Baris dengan bom membersihkan papan", "Bersihkan baris, kota akan tumbuh di sini"),
];

/// Index of the language matching a locale such as `ru_RU` or `pt-BR`.
pub fn from_locale(locale: &str) -> usize {
    let prefix = locale.get(..2).unwrap_or("en").to_ascii_lowercase();
    let prefix = if prefix == "in" { "id" } else { &prefix };
    LANGS.iter().position(|l| l.code == prefix)
        .unwrap_or(1) // Russian
}
