RSpec.describe Foo do
  it 'x' do
    expect(foo).to receive(:bar).and_yield(1)
  end
  let(:foo) { double }
end

RSpec.describe Bar do
  it 'keeps splat args' do
    allow(store).to receive(:fetch) { |*_args, &block| block.call }
  end
end
