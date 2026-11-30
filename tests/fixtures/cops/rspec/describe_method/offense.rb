RSpec.describe MyClass, 'do something' do
                        ^^^^^^^^^^^^^^ RSpec/DescribeMethod: The second argument to describe should be the method being tested. '#instance' or '.class'.
end

RSpec.describe Caching::Base,
               'фоновое обновление кэша' do
               ^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/DescribeMethod: The second argument to describe should be the method being tested. '#instance' or '.class'.
end
