expect { order.expire }.to(change { order.events })
some_method(a { |el| puts el })
some_method(a) { |el| puts el }
foo == bar { |b| b.baz }
foo = ->(bar) { bar.baz }
scope :active, -> { where(status: "active") }
env ENV.fetch("ENV") { "dev" }
allow(cop).to receive(:on_int) { raise RuntimeError }
foo[bar { |x| x }]
obj.attr = bar { |x| x }
render(json: queries.map) do |q|
  q
end
bar.map do |x|
  x
end
