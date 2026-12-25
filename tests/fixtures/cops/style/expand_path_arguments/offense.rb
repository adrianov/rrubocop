File.expand_path('..', __FILE__)
     ^^^^^^^^^^^ Style/ExpandPathArguments: Use `expand_path(__dir__)` instead of `expand_path('..', __FILE__)`.
File.expand_path('../..', __FILE__)
     ^^^^^^^^^^^ Style/ExpandPathArguments: Use `expand_path('..', __dir__)` instead of `expand_path('../..', __FILE__)`.
File.expand_path('.', __FILE__)
     ^^^^^^^^^^^ Style/ExpandPathArguments: Use `expand_path(__FILE__)` instead of `expand_path('.', __FILE__)`.
Pathname(__FILE__).parent.expand_path
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/ExpandPathArguments: Use `Pathname(__dir__).expand_path` instead of `Pathname(__FILE__).parent.expand_path`.
Pathname.new(__FILE__).parent.expand_path
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/ExpandPathArguments: Use `Pathname.new(__dir__).expand_path` instead of `Pathname.new(__FILE__).parent.expand_path`.
