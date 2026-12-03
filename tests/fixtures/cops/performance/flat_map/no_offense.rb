[1, 2, 3].flat_map { |e| [e, e] }
[1, 2, 3].map { |e| [e, e] }.flatten
[1, 2, 3].map { |e| [e, e] }.flatten(2)
[1, 2, 3].map { |e| [e, e] }.flatten(depth)
[1, 2, 3].map(&:foo).flatten
[1, 2, 3].map.flatten(1)
[1, 2, 3].map(1).flatten(1)
[1, 2, 3].select { |e| e }.flatten(1)
[1, 2, 3].flatten(1)
