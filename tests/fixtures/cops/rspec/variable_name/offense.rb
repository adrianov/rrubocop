RSpec.describe Foo do
  let(:userName) { 1 }
      ^^^^^^^^^ RSpec/VariableName: Use snake_case for variable names.
end

RSpec.describe Bar do
  let(:'Dixy-Api-Token') { 1 }
      ^^^^^^^^^^^^^^^^^ RSpec/VariableName: Use snake_case for variable names.
end
