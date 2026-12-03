RSpec.describe Foo do
  it 'x' do
    expect { raise 'err' }.to raise_error
                              ^^^^^^^^^^^ RSpec/UnspecifiedException: Specify the exception being captured
  end
end
