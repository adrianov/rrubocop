something.map { |x| x.name }.to_set
          ^^^ Style/MapToSet: Pass a block to `to_set` instead of calling `map.to_set`.

something.collect { |x| x.name }.to_set
          ^^^^^^^ Style/MapToSet: Pass a block to `to_set` instead of calling `collect.to_set`.

something.map(&:name).to_set
          ^^^ Style/MapToSet: Pass a block to `to_set` instead of calling `map.to_set`.

something&.map { |x| x.name }.to_set
           ^^^ Style/MapToSet: Pass a block to `to_set` instead of calling `map.to_set`.
