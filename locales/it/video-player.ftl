vp-skip-forwards-backwards-tooltip =
    Salta { $direction ->
        [forwards] avanti
       *[backwards] indieto
    } { $seconds } { $seconds ->
        [one] secondo
       *[other] secondi
    }
vp-menu-deinterlace-toast =
    .on = Deinterlacciamento: { vp-menu-deinterlace-options.on }
    .off = Deinterlacciamento: { vp-menu-deinterlace-options.off }
vp-duration-tooltip =
    .total = Cambia a tempo rimanente
    .remaining = Cambia a durata totale
vp-unnamed-item = Oggetto senza nome
vp-next-up-action =
    .play = Avvia ora
    .hide = Nascondi
vp-fullscreen-tooltip =
    { $enter ->
        [true] Accedi
       *[false] Esci
    } Schermo intero
vp-audio-track-tooltip = Tracce audio
vp-next-up-starting =
    Prossimo episodio in { $remaining } { $remaining ->
        [one] secondo
       *[other] secondi
    }…
vp-next-prev-episode-tooltip =
    { $direction ->
        [next] Prossimo
       *[previous] Precedente
    } episodio
vp-subtitle-track-external = Traccia sottotitoli esterna
vp-play-pause-tooltip =
    { $playing ->
        [true] Pausa
       *[false] Riprendi
    }
vp-skip-intro =
    .manual = Salta intro
    .auto = Salto intro in { $seconds }…
vp-audio-track-menu = Traccia audio
vp-subtitle-track-menu = Traccia sottotitoli
vp-subtitle-track-off = Spento
vp-no-subtitles-available = Nessun sottotitolo disponibile.
vp-volume-mute-tooltip =
    { $muted ->
        [true] Riattivare l'audio
       *[false] Muta
    }
vp-playback-speed-tooltip = Velocità di riproduzione
vp-playback-speed-normal = Normale
vp-playback-speed-toast = Velocità di riproduzione: { $speed }x
vp-unnamed-track = Traccia senza nome
vp-backend-gst-track-name = { $displayName } – { $title }
vp-menu-hwdec = Decodifica hardware
vp-menu-deinterlace = Deinterlacciamento
vp-menu-deinterlace-options =
    .on = Attivo
    .off = Spento
    .auto = Auto
vp-menu-debug = Debug
vp-menu-debug-copy-stream-url = Copia URL dello stream
vp-menu-debug-mpv-props = Proprietà di MPV
vp-subtitle-track-tooltip =
    { $subtitlesAvailable ->
        [true] Tracce sottotitoli
       *[false] Nessun sottotitolo disponibile
    }
vp-menu-debug-copy-stream-url-toast =
    .success = URL dello stream copiato negli appunti
    .fail = Copia negli appunti dell'URL dello stream fallita
vp-backend-mpv-track-name =
    .title-and-language = { $title } – { $language }
    .id-and-language = Traccia { $id } – { $language }
    .id = Traccia { $id }
