RSpec.describe Foo do
  let(:foo) { bar }
  let(:something) { other }
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/EmptyLineAfterFinalLet: Add an empty line after the last `let`.
  it { does_something }
end