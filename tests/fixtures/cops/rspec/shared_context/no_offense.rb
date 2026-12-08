RSpec.shared_examples 'examples only' do
  it 'works' do
  end
end

RSpec.shared_context 'setup only' do
  let(:x) { 1 }
end

# Nested examples under describe still count as examples.
RSpec.shared_examples 'geo targetable' do
  subject(:record) { build(:thing) }

  describe 'validations' do
    it 'is valid' do
      expect(record).to be_valid
    end
  end
end
