RSpec.describe Foo do
  it 'x' do
    allow(Foo).to receive(:bar).and_return('baz')
    allow(Foo).to receive(:bar) { other.baz }
  end
  let(:other) { double }
end
