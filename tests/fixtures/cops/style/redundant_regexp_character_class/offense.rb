value = /[a]/.match?(text)
         ^^^ Style/RedundantRegexpCharacterClass: Redundant single-element character class, `[a]` can be replaced with `a`.

other = /[\d]/.match?(other)
         ^^^^ Style/RedundantRegexpCharacterClass: Redundant single-element character class, `[\d]` can be replaced with `\d`.

third = %r{[#]}.match?(third)
           ^^^ Style/RedundantRegexpCharacterClass: Redundant single-element character class, `[#]` can be replaced with `\#`.
