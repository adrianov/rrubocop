RSpec.shared_examples 'examples only' do
  it 'works' do
  end
end

RSpec.shared_context 'setup only' do
  let(:x) { 1 }
end
