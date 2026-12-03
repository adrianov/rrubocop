RSpec.describe Foo do
  it 'x' do
    expect(foo).to receive(:bar).and_yield(1)
  end
  let(:foo) { double }
end
