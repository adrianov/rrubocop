RSpec.describe Foo do
  subject { Foo.new }

  it 'x' do
    subject
    expect { subject }.to change { 1 }
    ^^^^^^^^^^^^^^^^^^ RSpec/RepeatedSubjectCall: Calls to subject are memoized, this block is misleading
  end
end
