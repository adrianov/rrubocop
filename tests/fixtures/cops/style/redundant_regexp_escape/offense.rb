value = /a\-b/.match?(text)
          ^^ Style/RedundantRegexpEscape: Redundant escape inside regexp literal.

other = %r{foo\/bar}.match?(other)
              ^^ Style/RedundantRegexpEscape: Redundant escape inside regexp literal.

third = /\-x/.match?(third)
         ^^ Style/RedundantRegexpEscape: Redundant escape inside regexp literal.
