media-details-refresh-button = Osveži
media-details-unnamed-item = Nepoimenovana vsebina
media-details-unnamed-episode = Nepoimenovana epizoda
media-details-unnamed-season = Nepoimenovana sezona
media-details-episode-list-empty = Za to sezono ni najdenih nobenih epizod.
media-details-watched = Že ogledano
media-details-unwatched = Še neogledano
media-details-play-button =
    { $resume ->
        [true] Nadaljuj
       *[false] Predvajaj
    }
    .with-episode-and-season =
        { $resume ->
            [true] Nadaljuj
           *[false] Predvajaj
        } S{ $seasonNumber }:E{ $episodeNumber }
    .next-episode = Predvajaj naslednjo epizodo
media-details-backdrop-error = Neuspešno nalaganje medijske vsebine
media-details-years = { $startYear } – { $endYear }
    .until-present = { $startYear } – zdaj
    .present = Zdaj
media-details-run-time =
    { $hours ->
        [0] { $minutes }m
       *[other] { $hours }h { $minutes }m
    }
media-details-season-tooltip =
    Ta sezona ima { $unplayedItemCount } { $unplayedItemCount ->
        [one] nepredvajano episodo
        [two] nepredvajani epizodi
        [three] nepredvajane epizode
        [four] nepredvajane epizode
       *[other] nepredvajanih epizod
    }
    .unknown-item-count = Ta sezona ima nepredvajane epizode
