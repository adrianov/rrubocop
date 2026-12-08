RSpec.describe Foo do
  it 'does this' do
  end

  it 'does that' do
  end

  it { one }
  it { two }

  context 'trailing enable comment' do
    # rubocop:disable Style/Semicolon
    it { one }
    it { two }
    # rubocop:enable Style/Semicolon
  end
end
