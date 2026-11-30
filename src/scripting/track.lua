--- Reads the current value of this track or scalar channel.
---@generic T
---@param self Kinematic.Track<T>
---@return T
function Track:get() end

--- Schedules a value or binding at the current timeline time.
--- A track or function supplies values in one direction until a later write or tween takes over.
--- Inside a signal, the input is sampled immediately and the write applies to that frame.
---@generic T
---@param self Kinematic.Track<T>
---@param value Kinematic.TrackInput<T>
function Track:set(value) end

--- Creates an animation toward a concrete absolute value.
--- Preparing the animation does not schedule it; call :play(duration, easing).
---@generic T
---@param self Kinematic.Track<T>
---@param value T
---@return Kinematic.Animation
function Track:to(value) end

--- Creates an animation adding a relative increment.
--- Repeated :play calls apply the increment at each scheduled start.
---@generic T
---@param self Kinematic.Track<T>
---@param delta T
---@return Kinematic.Animation
function Track:by(delta) end

--- Creates an animation with explicit start and finish values.
--- Both values must match the track type. Call :play to schedule it.
---@generic T
---@param self Kinematic.Track<T>
---@param from T
---@param to T
---@return Kinematic.Animation
function Track:from(from, to) end

--- Schedules a callback receiving this track and the frame after scene evaluation.
--- Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.
---@generic T
---@param self Kinematic.Track<T>
---@param callback fun(track:Kinematic.Track<T>, frame:Kinematic.Frame)
---@return Kinematic.Signal
function Track:signal(callback) end
