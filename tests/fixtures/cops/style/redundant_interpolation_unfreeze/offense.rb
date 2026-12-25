value = +"#{name}"
        ^ Style/RedundantInterpolationUnfreeze: Don't unfreeze interpolated strings as they are already unfrozen.

other = "#{a}#{b}".dup
                   ^^^ Style/RedundantInterpolationUnfreeze: Don't unfreeze interpolated strings as they are already unfrozen.
