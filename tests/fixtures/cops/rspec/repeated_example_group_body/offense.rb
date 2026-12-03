describe 'outer' do
  describe 'feature x' do
    it { cool_predicate }
  end

  describe 'feature y' do
  ^^^^^^^^^^^^^^^^^ RSpec/RepeatedExampleGroupBody: Repeated describe block body on line(s) 2.
    it { cool_predicate }
  end
end