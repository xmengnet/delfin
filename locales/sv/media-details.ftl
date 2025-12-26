media-details-play-button =
    { $resume ->
        [true] Återuppta
       *[false] Spela upp
    }
    .with-episode-and-season =
        { $resume ->
            [true] Återuppta
           *[false] Spela upp
        } S{ $seasonNumber }:A{ $episodeNumber }
    .next-episode = Spela upp nästa avsnitt
