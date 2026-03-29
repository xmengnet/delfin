vp-volume-mute-tooltip =
    { $muted ->
        [true] Stummschaltung aufheben
       *[false] Stummschalten
    }
vp-unnamed-track = Unbenannte Spur
vp-subtitle-track-tooltip =
    { $subtitlesAvailable ->
        [true] Untertitel
       *[false] Keine Untertitel verfügbar
    }
vp-subtitle-track-off = Aus
vp-backend-gst-track-name = { $displayName } – { $title }
vp-audio-track-tooltip = Tonspuren
vp-no-subtitles-available = Keine Untertitel verfügbar.
vp-audio-track-menu = Tonspur
vp-duration-tooltip =
    .total = Verbleibende Dauer anzeigen
    .remaining = Gesamtdauer anzeigen
vp-next-prev-episode-tooltip =
    { $direction ->
        [next] Nächste
       *[previous] Vorherige
    } Folge
vp-unnamed-item = Unbenanntes Element
vp-play-pause-tooltip =
    { $playing ->
        [true] Pause
       *[false] Abspielen
    }
vp-fullscreen-tooltip =
    { $enter ->
        [true] Vollbild
       *[false] Vollbildmodus beenden
    }
vp-skip-forwards-backwards-tooltip =
    { $seconds } { $seconds ->
        [one] Sekunde
       *[other] Sekunden
    } { $direction ->
        [forwards] vorspulen
       *[backwards] zurückspulen
    }
vp-subtitle-track-external = Externer Untertitel
vp-skip-intro =
    .manual = Vorspann überspringen
    .auto = Überspringe Vorspann in { $seconds }…
vp-subtitle-track-menu = Untertitelspur
vp-next-up-starting =
    Nächste Folge beginnt in { $remaining } { $remaining ->
        [one] Sekunde
       *[other] Sekunden
    }…
vp-backend-mpv-track-name =
    .title-and-language = { $title } – { $language }
    .id-and-language = Track { $id } – { $language }
    .id = Track { $id }
vp-next-up-action =
    .play = Jetzt abspielen
    .hide = Ausblenden
vp-playback-speed-tooltip = Wiedergabegeschwindigkeit
vp-playback-speed-normal = Normal
vp-playback-speed-toast = Abspielgeschwindigkeit: { $speed }x
vp-menu-hwdec = Hardware-Dekodierung
vp-menu-deinterlace = Deinterlacing
vp-menu-deinterlace-toast =
    .on = Deinterlacing: { vp-menu-deinterlace-options.on }
    .off = Deinterlacing: { vp-menu-deinterlace-options.off }
vp-menu-deinterlace-options =
    .on = An
    .off = Aus
    .auto = Auto
vp-menu-debug = Debug
vp-menu-debug-copy-stream-url = Stream-URL kopieren
vp-menu-debug-copy-stream-url-toast =
    .success = Stream-URL in Zwischenablege kopiert
    .fail = Stream-URL konnte nicht kopiert werden
vp-menu-debug-mpv-props = MPV-Einstellungen
