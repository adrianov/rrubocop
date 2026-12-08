[].detect { |item| true }
[].find { |item| true }
[].select { |item| true }
[].select { |item| true }.first(2)
[].select { |item| true }.last(2)
[].select { |item| true }[1]
[].select { |item| true }[-2]
[].select { |item| true }.second
[].select.first
[].select { }.first
[].select(1).first
[].lazy.[].select { |item| true }&.first
[].select { |item| true }&.last
[].lazy.select(&:foo).first
[].lazy.filter { |item| true }.first
[].select { |item| true }&.first
[].select { |item| true }&.last
[].select { _1.foo }.first
