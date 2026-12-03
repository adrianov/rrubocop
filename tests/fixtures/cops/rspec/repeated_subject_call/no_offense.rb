RSpec.describe Foo do
  subject { Foo.new }

  it 'x' do
    expect { subject.foo }.to change { 1 }
    expect { subject.bar }.to change { 2 }
  end
end
