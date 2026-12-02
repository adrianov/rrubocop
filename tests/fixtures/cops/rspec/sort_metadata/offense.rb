RSpec.describe 'Admin AdminUsers with dynamic roles', type: :request, settings_clear_cache: true do
                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/SortMetadata: Sort metadata alphabetically.
end

describe 'Something', :b, :a do
                      ^^^^^^ RSpec/SortMetadata: Sort metadata alphabetically.
end

context 'Something', foo: 'bar', baz: true do
                     ^^^^^^^^^^^^^^^^^^^^^ RSpec/SortMetadata: Sort metadata alphabetically.
end

describe 'x', :b, {c: true, a: true} do
              ^^^^^^^^^^^^^^^^^^^^^^ RSpec/SortMetadata: Sort metadata alphabetically.
end

describe 'x', {c: true, a: true} do
              ^^^^^^^^^^^^^^^^^^ RSpec/SortMetadata: Sort metadata alphabetically.
end

describe 'x', :b, :a, {} do
              ^^^^^^ RSpec/SortMetadata: Sort metadata alphabetically.
end
