RSpec.describe Foo do
  it 'x' do
    allow(Foo).to receive(:bar) { 'baz' }
                                ^ RSpec/ReturnFromStub: Use `and_return` for static values.
  end
end
