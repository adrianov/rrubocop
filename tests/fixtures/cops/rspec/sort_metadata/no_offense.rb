RSpec.describe 'Admin AdminUsers with dynamic roles', settings_clear_cache: true, type: :request do
end

describe 'Something', :a, :b do
end

context 'Something', baz: true, foo: 'bar' do
end

describe 'Something', 'description', :a, :b, :z do
end

context 'Something', :z, variable, :a, :b do
end

describe 'x', :b, {a: true, c: true} do
end

describe 'x', {a: true, c: true} do
end

describe 'x', :a, :b, {} do
end
