RSpec.describe Foo do
  it 'x' do
    allow(foo).to receive(:bar).and_return(1)
    expect(foo).to receive(:bar)
  end
  let(:foo) { double }
end
