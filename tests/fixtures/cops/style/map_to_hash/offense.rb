something.map { |x| [x, x.to_s] }.to_h
          ^^^ Style/MapToHash: Pass a block to `to_h` instead of calling `map.to_h`.

something.collect { |k, v| [k.to_sym, v] }.to_h
          ^^^^^^^ Style/MapToHash: Pass a block to `to_h` instead of calling `collect.to_h`.

something.map(&:price).to_h
          ^^^ Style/MapToHash: Pass a block to `to_h` instead of calling `map.to_h`.

something&.map { |x| [x, 1] }.to_h
           ^^^ Style/MapToHash: Pass a block to `to_h` instead of calling `map&.to_h`.
