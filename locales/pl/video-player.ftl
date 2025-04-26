vp-volume-mute-tooltip =
    { $muted ->
        [true] Odcisz
       *[false] Wycisz
    }
vp-unnamed-track = Nienazwana ścieżka
vp-subtitle-track-tooltip =
    { $subtitlesAvailable ->
        [true] Ścieżki napisów
       *[false] Brak dostępnych ścieżek napisów
    }
vp-subtitle-track-off = Wyłącz
vp-backend-gst-track-name = { $displayName } – { $title }
vp-audio-track-tooltip = Ścieżki dźwiękowe
vp-no-subtitles-available = Brak dostępnych napisów.
vp-audio-track-menu = Ścieżka dźwiękowa
vp-duration-tooltip =
    .total = Przełącz na pozostały czas
    .remaining = Przełącz na całkowity czas trwania
vp-next-prev-episode-tooltip =
    { $direction ->
        [next] Następny
       *[previous] Poprzedni
    } odcinek
vp-play-pause-tooltip =
    { $playing ->
        [true] Pauza
       *[false] Wznów
    }
vp-fullscreen-tooltip =
    { $enter ->
        [true] Przejdź w tryb pełnoekranowy
       *[false] Wyjdź z trybu pełnoekranowego
    }
vp-subtitle-track-external = Zewnętrzna ścieżka napisów
vp-skip-intro =
    .manual = Pomiń czołówkę
    .auto = Pomijanie czołówki za { $seconds }…
vp-subtitle-track-menu = Ścieżka napisów
vp-next-up-starting =
    Następny odcinek włączy się za { $remaining } { $remaining ->
        [one] sekundę
       *[other] sekund
    }…
vp-backend-mpv-track-name =
    .title-and-language = { $title } – { $language }
    .id-and-language = Ścieżka { $id } – { $language }
    .id = Ścieżka { $id }
vp-next-up-action =
    .play = Odtwórz teraz
    .hide = Ukryj
vp-unnamed-item = Nienazwany element
vp-playback-speed-tooltip = Prędkość odtwarzania
vp-playback-speed-normal = Normalna
vp-skip-forwards-backwards-tooltip =
    Przewiń { $direction ->
        [forwards] do przodu
       *[backwards] do tyły
    } { $seconds } { $seconds ->
        [one] sekundę
       *[other] sekundy
    }
vp-playback-speed-toast = Prędkość odtwarzania: { $speed }x
vp-menu-hwdec = Sprzętowe Dekodowanie
vp-menu-debug = Debugowanie
vp-menu-debug-copy-stream-url = Skopiuj URL strumienia
vp-menu-deinterlace = Przeplot
vp-menu-deinterlace-toast =
    .on = Przeplot: { vp-menu-deinterlace-options.on }
    .off = Przeplot: { vp-menu-deinterlace-options.off }
vp-menu-deinterlace-options =
    .on = Włączone
    .off = Wyłączone
    .auto = Automatycznie
vp-menu-debug-copy-stream-url-toast =
    .success = URL strumienia skopiowany do schowka
    .fail = Nie udało się skopiować URL strumienia do schowka
vp-menu-debug-mpv-props = Właściwości MPV
