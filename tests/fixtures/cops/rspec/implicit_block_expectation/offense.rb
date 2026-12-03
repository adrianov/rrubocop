describe Foo do
  subject { -> { do_something } }
  it { is_expected.to change(something).to(new_value) }
       ^^^^^^^^^^^ RSpec/ImplicitBlockExpectation: Avoid implicit block expectations.
end