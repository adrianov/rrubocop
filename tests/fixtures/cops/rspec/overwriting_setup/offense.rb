describe Foo do
  let(:foo) { bar }
  let(:foo) { baz }
  ^^^^^^^^^ RSpec/OverwritingSetup: `foo` is already defined.
end