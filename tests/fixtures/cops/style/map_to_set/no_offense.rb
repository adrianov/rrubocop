something.map { |x| x.name }
something.to_set { |x| x.name }
something.map(&:name).to_a
Set.new(something.map(&:name))
