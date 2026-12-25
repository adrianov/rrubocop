# rubocop:disable Style/For # rubocop:disable Metrics/AbcSize
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/DoubleCopDisableDirective: More than one disable comment on one line.
def f # rubocop:disable Style/For # rubocop:disable Metrics/AbcSize
      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/DoubleCopDisableDirective: More than one disable comment on one line.
end
# rubocop:todo Foo # rubocop:todo Bar
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/DoubleCopDisableDirective: More than one disable comment on one line.
