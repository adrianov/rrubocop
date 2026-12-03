RSpec.describe Foo do
  it 'x' do
    expect { raise 'err' }.to raise_error(StandardError)
    expect { }.not_to raise_error
  end
end
