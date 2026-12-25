travel_to(Time.now)
^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to Time.new
^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(DateTime.now)
^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(Time.current)
^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(Time.zone.now)
^^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(Time.now.in_time_zone)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(Time.current.to_time)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(Time.zone.now, &blk)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.

travel_to(::Time.zone.now)
^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/FreezeTime: Use `freeze_time` instead of `travel_to`.
