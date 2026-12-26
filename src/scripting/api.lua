---@meta

k = {}

--- Project safe area in centered scene coordinates, with margins applied.
---@return Kinematic.Rect2
function k.margin() end

--- Position written as {line, column}. Both start at 1; columns count Unicode characters.
---@class Kinematic.CodePosition
---@field [integer] integer
local CodePosition = {}

--- Text interval. Prefer code:word, code:lines, code:find, or code:find_all to build it.
--- Manual form: {{start_line, start_column}, {end_line, end_column}}. The end is exclusive.
---@class Kinematic.CodeRange
---@field [integer] Kinematic.CodePosition
local CodeRange = {}

--- List mixing intervals, search results, and other lists. Missing search results are ignored.
---@class Kinematic.CodeRangeList
---@field [integer] Kinematic.CodeRange|Kinematic.CodeRangeList|nil
local CodeRangeList = {}

--- One interval or a list of intervals. Lists may be nested.
---@alias Kinematic.CodeRanges Kinematic.CodeRange|Kinematic.CodeRangeList

--- One LaTeX mark identifier or a list of identifiers.
---@alias Kinematic.LatexSelection string|integer|(string|integer)[]

--- Vector, color, quaternion, or quad value.
---@alias Kinematic.Value Kinematic.Vec2|Kinematic.Vec3|Kinematic.Color|Kinematic.Quaternion|Kinematic.Quad

--- Reusable animation exposing :delay and :play. Preparing it leaves the timeline unchanged.
---@class Kinematic.Animation
local Animation = {}

--- Returns a copy with an initial delay for all tracks. Preparing it leaves the timeline unchanged.
--- Seconds must be finite and nonnegative. Replaces any previous delay; each play includes the delay in its duration.
---@param seconds number
---@return Kinematic.Animation
function Animation:delay(seconds) end

--- Schedules an independent execution at the current scene time, including its configured delay.
--- Duration is in seconds and defaults to zero for an instantaneous change. Easing accepts only snake_case strings and defaults to "cubic_in_out".
---@param duration? number
---@param easing? Kinematic.Easing
function Animation:play(duration, easing) end

--- A typed scene track or one of its scalar channels.
---@class Kinematic.Track<T>
local Track = {}

--- A concrete value, a source track, or a read-only expression evaluated at the sampled time.
---@alias Kinematic.TrackInput<T> T|Kinematic.Track<T>|(fun(): T)

--- Scene object exposing tracks, hierarchy operations, animations, and signals.
---@class Kinematic.Object
local Object = {}

--- Reads the current value of a named track.
--- Names may include scalar channels, such as position.x.
---@param name string
---@return any
function Object:get(name) end

--- Returns the track with the given name, including names that collide with methods.
--- Accepts channels such as position.x and uniform names such as uniforms.gain.
---@param name string
---@return Kinematic.Track
function Object:track(name) end

--- Creates an animation toward concrete track destinations.
--- Accepts partial channels such as {position={x=100}}. Preparation leaves the timeline unchanged; call :play to schedule it.
---@param fields table
---@return Kinematic.Animation
function Object:to(fields) end

--- Creates an animation adding relative track increments.
--- Omitted channels remain unchanged. Each :play resolves its starting values at its own scheduled time.
---@param fields table
---@return Kinematic.Animation
function Object:by(fields) end

--- Creates an animation with explicit start and finish pairs for each track or channel.
--- Example: object:from {opacity={0,1}}:play(1). Overlapping destinations are errors.
---@param fields table
---@return Kinematic.Animation
function Object:from(fields) end

--- Attaches a child subtree at the current schedule time.
--- The receiver must support children, and both objects must belong to the same scene. Newly constructed objects stay inactive until attached.
---@generic T: Kinematic.Object
---@param child T
---@return T
function Object:add(child) end

--- Moves this object to a new container for the whole timeline, preserving local properties and lifetime.
---@param node Kinematic.Object
function Object:reparent(node) end

--- Ends this object subtree lifetime at the current schedule time.
--- Entities and hierarchy edges are retained so seeking backward restores the object.
function Object:remove() end

--- Schedules a callback after scene evaluation while the object is active.
--- Receives the object and {time,index,dt}. Writes are temporary for that frame; the returned signal supports :stop().
---@param callback fun(object: Kinematic.Object, frame: {time:number,index:integer,dt:number})
---@return Kinematic.Signal
function Object:signal(callback) end

--- Parameters for an immutable procedural audio resource; times are seconds and frequencies are Hz.
---@class Kinematic.AudioSynthOptions
---@field preset? "boink"|"pluck"|"click"|"impact"|"whoosh" Overridable starting parameters.
---@field waveform? "sine"|"triangle"|"noise" Default sine.
---@field frequency? number Initial frequency, 1–20000; default 440.
---@field end_frequency? number Final frequency of a linear sweep, 1–20000.
---@field attack? number Attack time, 0–10; default 0.004.
---@field decay? number Decay time, 0–10; default 0.08.
---@field sustain? number Sustain level, 0–1; default 0.3.
---@field hold? number Time at sustain level, 0–10; default 0.03.
---@field release? number Release time, 0–10; default 0.15.
---@field noise? number White noise blend, 0–1; default 0.
---@field overtone? number Second sine harmonic gain, 0–1; default 0.
---@field cutoff? number Low-pass cutoff, 20–20000; default 12000.
---@field seed? integer Deterministic noise seed, 0–4294967295; default 0.

--- Immutable audio content shared by players and occurrences.
---@class Kinematic.AudioResource
---@field duration number Read-only duration in seconds.

---@class Kinematic.AudioPlaybackOptions
---@field gain? number Volume, 0–1; default 0.2 on a new player.
---@field pan? number Stereo balance, -1–1; default 0.

---@class Kinematic.AudioOptions: Kinematic.AudioPlaybackOptions
---@field source Kinematic.AudioResource Shared immutable content.

--- Scene-local audio player with independent playback defaults.
---@class Kinematic.Audio
local Audio = {}

--- Schedules an occurrence without advancing the animator; overrides affect only this occurrence.
--- In simulation updates, use a declared audio input; the occurrence uses the step time.
---@param options? Kinematic.AudioPlaybackOptions
function Audio:play(options) end

--- Creates a silent player. Scheduled tails contribute to scene duration; repeat scopes are rejected.
---@param options Kinematic.AudioOptions
---@return Kinematic.Audio
function k.audio(options) end

--- Schedules an instantaneous switch between the built-in 2D and 3D world canvases.
--- The dimension must be "2d" or "3d".
---@param dimension "2d"|"3d"
function k.view(dimension) end

--- Advances the current scheduling scope by a nonnegative duration in seconds.
---@param seconds number
function k.wait(seconds) end

--- Places a Timeline marker at the current scheduling time.
--- Click to pause playback and seek to the marker. Double-click to open the Lua call site.
--- Use markers outside of loop callbacks.
---@param name? string Optional label shown on hover.
---@param color? Kinematic.Color Marker color. Defaults to the editor accent.
function k.marker(name, color) end

--- Adds a named editable wait at the current timeline position.
--- Its duration can be adjusted in the editor.
---@param name string
function k.event(name) end

--- Retrieves an editable world-space trajectory by scene-local ID.
--- The optional start locks the first vertex to that position for this revision.
---@param id string
---@param start? Kinematic.Vec2
---@return Kinematic.Trajectory
function k.trajectory(id, start) end

---@class Kinematic.Trajectory
local Trajectory = {}

--- Returns a position in the current coordinates at normalized editor distance.
---@param progress number Distance fraction, clamped to the range from zero to one.
---@return Kinematic.Vec2
function Trajectory:point(progress) end

--- Returns the unit direction in the current coordinates, or zero for a stationary point.
---@param progress number Distance fraction, clamped to the range from zero to one.
---@return Kinematic.Vec2
function Trajectory:tangent(progress) end

--- Returns the approximate length in the current units.
---@return number
function Trajectory:length() end

--- Samples the same editor trajectory in local coordinates using (point - origin) / scale.
--- Omitted arguments keep their current values. Scale components may be negative, but must be finite and nonzero.
---@param origin? Kinematic.Vec2
---@param scale? Kinematic.Vec2
---@return Kinematic.Trajectory
function Trajectory:to_local(origin, scale) end

--- Returns the origin in editor coordinates. Defaults to a zero vector.
---@return Kinematic.Vec2
function Trajectory:origin() end

--- Returns the editor units per local unit on each axis. Defaults to (1, 1).
---@return Kinematic.Vec2
function Trajectory:scale() end

--- Schedules the callback animations simultaneously.
--- The parent timeline advances by the longest child duration.
---@param schedule fun()
function k.all(schedule) end

--- Schedules the callback animations sequentially on the current timeline.
---@param schedule fun()
function k.chain(schedule) end

--- Schedules a sequential callback after an initial delay relative to the current scheduling position.
--- Seconds must be finite and nonnegative. The delay and callback duration advance the parent timeline.
---@param seconds number
---@param schedule fun()
function k.delay(seconds, schedule) end

--- Schedules the callback without advancing or extending the parent timeline.
--- Animations inside the callback are sequential unless grouped with k.all.
---@param schedule fun()
function k.parallel(schedule) end

--- Repeats one positive finite animation cycle without advancing the parent timeline.
--- The callback executes once; its animations repeat until their lifetime ends. Nested loops and object creation, attachment, or removal within a cycle are rejected.
---@param schedule fun()
function k.loop(schedule) end

--- Returns the built-in 2D canvas. Available in callbacks and imported modules for the current scene.
--- Attach 2D objects with k.world_2d():add(object).
---@return Kinematic.Canvas2D
function k.world_2d() end

--- Returns the built-in 3D canvas. Available in callbacks and imported modules for the current scene.
--- Attach 3D objects with k.world_3d():add(object).
---@return Kinematic.Canvas3D
function k.world_3d() end

--- Returns the internal root container shared by all scene contents. Available in callbacks and imported modules for the current scene.
--- Attach additional canvases here; use k.world_2d() and k.world_3d() for ordinary world objects.
---@return Kinematic.Object
function k.root() end

--- Creates a silent synthesizer resource; the envelope must last 0.001–10 seconds.
---@param options Kinematic.AudioSynthOptions
---@return Kinematic.AudioResource
function k.audio_synth(options) end

--- Loads a project-relative WAV, MP3, OGG, or FLAC file using FFmpeg; creation does not play it.
---@param path string
---@return Kinematic.AudioResource
function k.load_audio(path) end


--- Creates a two-dimensional value with x and y components.
--- Use it for positions, dimensions, and other vector properties.
---@param x number
---@param y number
---@return Kinematic.Vec2
function k.vec2(x, y) end

--- Creates a three-dimensional value with x, y, and z components.
---@param x number
---@param y number
---@param z number
---@return Kinematic.Vec3
function k.vec3(x, y, z) end

--- Creates a color from RGB/RGBA channels, a hex string, or a named color.
--- Channels accept integers or decimals from 0 to 1; omitted alpha defaults to 1.
--- Named colors are case-insensitive: transparent, red, green, blue, yellow, orange, purple, pink, cyan, magenta, black, white, gray, grey, maroon, olive, lime, teal, and navy.
--- Additional names: aqua, fuchsia, silver, coral, tomato, salmon, gold, khaki, turquoise, violet, indigo, brown, chocolate, beige, ivory, lavender, plum, orchid, crimson, rebeccapurple, dark_red, dark_green, dark_blue, light_blue, sky_blue, steel_blue, royal_blue, forest_green, sea_green, and slate_gray.
--- Examples: k.color("#60A5FA"), k.color("red"):set_a(0.5), or k.color(0, 0, 0, 0.5).
---@param color string|number
---@param g? number
---@param b? number
---@param a? number
---@return Kinematic.Color
function k.color(color, g, b, a) end

--- Creates a quaternion from x, y, z, and w components.
--- Use k.axis_angle for an axis and an angle in radians.
---@param x number
---@param y number
---@param z number
---@param w number
---@return Kinematic.Quaternion
function k.quat(x, y, z, w) end

--- Frame information supplied to signals and simulation update callbacks.
---@class Kinematic.Frame
---@field time number Evaluation time in seconds.
---@field index integer Evaluation frame index.
---@field dt number Frame duration in seconds.

--- Scheduled callback handle. Call :stop to end its lifetime.
---@class Kinematic.Signal
local Signal = {}

--- Ends the signal lifetime at the current scheduling time.
function Signal:stop() end

--- Captured object property values accepted by :restore.
---@class Kinematic.Snapshot
--- Captures current tracked fields, dynamic properties, and shader uniforms.
--- Pass the returned snapshot to :restore(snapshot); it belongs to this object.
---@return Kinematic.Snapshot
function Object:snapshot() end

--- Pushes the current track values onto this object snapshot stack.
--- A later :restore() without an argument pops the saved values.
function Object:save() end

--- Creates an animation toward an explicit snapshot, or pops the last :save() snapshot.
--- The snapshot must belong to this object. Call :play to schedule the restoration.
---@param snapshot? Kinematic.Snapshot
---@return Kinematic.Animation
function Object:restore(snapshot) end

--- Creates an animation toward the initial track values. Initial links and expressions are sampled at construction time.
--- Call :play to schedule the reset.
---@return Kinematic.Animation
function Object:reset() end

--- Returns child object handles in hierarchy order.
---@return Kinematic.Object[]
function Object:children() end

--- Returns the parent object, or nil when there is no parent.
---@return Kinematic.Object?
function Object:parent() end

--- Returns the first ancestor whose :type_name() matches the supplied name.
--- Returns nil when no ancestor matches.
---@param type_name string
---@return Kinematic.Object?
function Object:ancestor(type_name) end

--- Returns the native object type name or the configured name of a scripted object.
---@return string
function Object:type_name() end

--- Returns the child at a one-based position in hierarchy order.
--- The index must refer to an existing child.
---@param index integer
---@return Kinematic.Object
function Object:get_child(index) end

--- Attaches a child subtree at the specified one-based hierarchy position.
--- Both objects must belong to the same scene and the receiver must support children.
---@param child Kinematic.Object
---@param index integer
function Object:insert(child, index) end

--- Ends the lifetimes of the child subtrees at the current schedule time.
--- Seeking backward restores their earlier visibility.
function Object:remove_children() end

--- Moves this object to a one-based position among its siblings.
---@param index integer
function Object:move_to(index) end

--- Moves this object one position toward the end of its sibling list.
function Object:move_up() end

--- Moves this object one position toward the start of its sibling list.
function Object:move_down() end

--- Moves this object to the end of its sibling list, above its siblings.
function Object:move_to_top() end

--- Moves this object to the start of its sibling list, below its siblings.
function Object:move_to_bottom() end

--- Returns the local bounds using evaluated properties and simulation state.
--- This is also the callback implemented by custom objects.
---@return Kinematic.Rect2|Kinematic.Rect3
function Object:on_bounds() end

--- Returns the local bounding box dimensions as a vector.
---@return Kinematic.Value
function Object:box_size() end

--- Returns the transformation matrix composed through the object hierarchy.
---@return Kinematic.Matrix
function Object:global_matrix() end

--- Returns the position composed through the object hierarchy.
---@return Kinematic.Value
function Object:global_position() end

--- Returns the scale composed through the object hierarchy.
---@return Kinematic.Value
function Object:global_scale() end

--- Returns the rotation composed through the object hierarchy.
--- The result is radians for a 2D object or a quaternion for a 3D object.
---@return Kinematic.Value|number
function Object:global_rotation() end

--- Returns opacity composed through the hierarchy. Requires a 2D object.
---@return number
function Object:global_opacity() end

--- Samples a 2D or 3D image object at a local vec2 position and returns its color.
--- Requires an image source on the object.
---@param position Kinematic.Vec2
---@return Kinematic.Color
function Object:get_pixel_color(position) end

--- Creates an animation moving a 3D canvas camera to position and aiming at target.
--- Both values must be vec3. Call :play to schedule it.
---@param options {position:Kinematic.Value,target:Kinematic.Value}
---@return Kinematic.Animation
function Object:focus_camera(options) end

--- Sets simulation dependencies from own property names, property handles, or other simulation objects.
--- Dependencies are sampled at each fixed step. Cyclic dependencies are rejected.
---@param inputs table<string,Kinematic.Track|Kinematic.Object|Kinematic.Audio|string>
function Object:inputs(inputs) end

--- Returns an independent copy of the simulation state for inspection.
---@return table
function Object:state() end

--- Schedules one explicit simulation update at the current time.
--- Use auto_update to control automatic fixed-step updates.
function Object:update() end

--- Schedules a simulation checkpoint at the current time for later seek replay.
function Object:checkpoint() end

--- Schedules a callback that changes simulation state at the current time.
--- Mutable data must live in state; callbacks cannot capture mutable external upvalues.
---@param callback fun(state:table)
function Object:mutate(callback) end

--- Returns the live texture produced by a canvas object.
--- Use it as another object source or shader texture input.
---@return Kinematic.Texture
function Object:texture() end

--- Returns the axis-aligned scene rectangle visible to this 2D canvas camera, ignoring camera rotation.
---@return Kinematic.Rect2
function Object:camera_rect() end

--- Returns a shader uniform track by name.
--- Active scalar and floating-point vector uniforms are available from the shader declaration. They start at the GLSL default unless the object supplies an override.
---@param name string
---@return Kinematic.Track
function Object:uniform(name) end

--- Creates an independent scene track.
---@overload fun(initial:Kinematic.TrackDefinition):Kinematic.Track
---@overload fun(initial:Kinematic.Vec2):Kinematic.Vec2Track
---@overload fun(initial:Kinematic.Vec3):Kinematic.Vec3Track
---@overload fun(initial:Kinematic.Color):Kinematic.ColorTrack
---@overload fun(initial:Kinematic.Gradient):Kinematic.PaintTrack
---@overload fun(initial:Kinematic.Quaternion):Kinematic.QuaternionTrack
---@overload fun(initial:Kinematic.Quad):Kinematic.QuadTrack
---@generic T
---@param initial T
---@return Kinematic.Track<T>
function k.track(initial) end

--- Reusable declaration of named custom tracks.
---@class Kinematic.Component

--- A track schema, with its type determined by the required default.
---@class Kinematic.TrackDefinition
---@field default boolean|number|string|Kinematic.Value|Kinematic.Gradient Required initial value.
---@field min? number Optional lower bound for a numeric track.
---@field max? number Optional upper bound for a numeric track.
---@field choices? string[] Allowed snake_case values for a string track.

--- Declares a named component, whose tracks form a group in the Inspector.
--- The factory runs once per object instance and returns tracks created for that instance.
---@param name string Display name in capitalized words, such as "Motion 2D".
---@param fields (fun(): table<string,Kinematic.Track>)|table<string,Kinematic.TrackDefinition> Track factory or schema table.
---@return Kinematic.Component
function k.component(name, fields) end

--- Shared scripted object declaration metadata.
---@class Kinematic.ObjectOptions
---@field components? Kinematic.Component[] Named custom tracked field declarations.
---@field state? table Initial state copied independently for each instance.
---@field inputs? table<string,Kinematic.Track|Kinematic.Object|Kinematic.Audio|string> Declared simulation dependencies; omitted inputs use own tracks.

--- Scripted 2D callbacks; additional functions are ordinary instance methods or helpers.
---@class Kinematic.Object2DOptions: Kinematic.ObjectOptions
---@field on_draw? fun(self:Kinematic.Script2DView, context:Kinematic.Draw2D) Draws using evaluated properties and read-only state.
---@field on_bounds? fun(self:Kinematic.Script2DView):Kinematic.Rect2 Returns local bounds.
---@field on_update? fun(self:Kinematic.Script2DView, frame:Kinematic.Frame, inputs:table) Updates self.state at fixed steps; own values must be declared in inputs when inputs are explicit. Mutable external upvalues are rejected.

--- Scripted 3D callbacks; additional functions are ordinary instance methods or helpers.
---@class Kinematic.Object3DOptions: Kinematic.ObjectOptions
---@field on_draw? fun(self:Kinematic.Script3DView, context:Kinematic.Draw3D) Draws using evaluated properties and read-only state.
---@field on_bounds? fun(self:Kinematic.Script3DView):Kinematic.Rect3 Returns local bounds.
---@field on_update? fun(self:Kinematic.Script3DView, frame:Kinematic.Frame, inputs:table) Updates self.state at fixed steps; own values must be declared in inputs when inputs are explicit. Mutable external upvalues are rejected.

--- Callable scripted 2D definition; assign callbacks and functions directly on it.
---@class Kinematic.Object2DDefinition: Kinematic.Object2DOptions
---@operator call(Kinematic.Script2DOptions): Kinematic.Script2D

--- Callable scripted 3D definition; assign callbacks and functions directly on it.
---@class Kinematic.Object3DDefinition: Kinematic.Object3DOptions
---@operator call(Kinematic.Script3DOptions): Kinematic.Script3D

--- Declares a reusable 2D object; instantiate with Definition(options).
--- Define on_draw, on_bounds, on_update and ordinary functions inside or after the declaration.
---@param name string Object type name, such as "Meter".
---@param definition Kinematic.Object2DOptions
---@return Kinematic.Object2DDefinition
function k.object_2d(name, definition) end

--- Declares a reusable 3D object; instantiate with Definition(options).
--- Define on_draw, on_bounds, on_update and ordinary functions inside or after the declaration.
---@param name string Object type name, such as "Sculpture".
---@param definition Kinematic.Object3DOptions
---@return Kinematic.Object3DDefinition
function k.object_3d(name, definition) end

--- Creates a quaternion from a nonzero vec3 axis and a finite angle in radians.
--- The axis is normalized automatically.
---@param axis Kinematic.Vec3
---@param radians number
---@return Kinematic.Quaternion
function k.axis_angle(axis, radians) end

--- Creates a four-component value with a, b, c, and d channels.
--- For rectangle rounding, channels correspond to top-left, top-right, bottom-right, and bottom-left corners.
---@param a number
---@param b number
---@param c number
---@param d number
---@return Kinematic.Quad
function k.quad(a, b, c, d) end

--- Creates an immutable rectangle value from local coordinates and nonnegative dimensions.
--- Use k.panel(options) to create a rectangular scene object.
---@param x number
---@param y number
---@param width number
---@param height number
---@return Kinematic.Rect2
function k.rect2(x, y, width, height) end

--- Immutable rectangle value with coordinate, dimension, and anchor queries.
---@class Kinematic.Rect2
---@field x number X component or left coordinate.
---@field y number Y component or bottom coordinate.
---@field width number Rectangle width in local coordinates.
---@field height number Rectangle height in local coordinates.
local Rect2 = {}

--- Creates immutable 3D bounds from local coordinates and nonnegative dimensions.
---@param x number
---@param y number
---@param z number
---@param width number
---@param height number
---@param depth number
---@return Kinematic.Rect3
function k.rect3(x, y, z, width, height, depth) end

--- Immutable axis-aligned 3D bounding box.
---@class Kinematic.Rect3
---@field x number Minimum x coordinate.
---@field y number Minimum y coordinate.
---@field z number Minimum z coordinate.
---@field width number Width in local coordinates.
---@field height number Height in local coordinates.
---@field depth number Depth in local coordinates.
local Rect3 = {}

--- Deterministic mutable random generator that can be preserved in simulation state.
---@class Kinematic.Random
local Random = {}

--- Creates a deterministic random generator from a nonnegative integer seed.
--- Store it in simulation state to preserve its sequence during seek replay.
---@param seed integer
---@return Kinematic.Random
function k.random(seed) end

--- Returns a uniformly distributed number from 0 inclusive to 1 exclusive.
---@return number
function Random:number() end

--- Returns a uniformly distributed unsigned 32-bit integer.
---@return integer
function Random:integer() end

--- Returns a random boolean with equal probability for each value.
---@return boolean
function Random:boolean() end

--- Creates an independent deterministic generator derived from this seed and key.
--- Does not consume the parent generator sequence.
---@param key integer
---@return Kinematic.Random
function Random:fork(key) end

--- Mutable path used by local 2D drawing operations.
---@class Kinematic.Path
local Path = {}

--- Creates a mutable drawing path.
--- Use move_to, line_to, quad_to, cubic_to, and close to build its geometry.
---@return Kinematic.Path
function k.path() end

--- Starts a contour at the supplied local coordinates.
---@param x number
---@param y number
function Path:move_to(x, y) end

--- Adds a straight segment from the current point to x, y.
---@param x number
---@param y number
function Path:line_to(x, y) end

--- Adds a quadratic Bezier segment using x1, y1 as control point and x2, y2 as endpoint.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
function Path:quad_to(x1, y1, x2, y2) end

--- Adds a cubic Bezier segment with two control points and x3, y3 as endpoint.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param x3 number
---@param y3 number
function Path:cubic_to(x1, y1, x2, y2, x3, y3) end

--- Closes the current contour by connecting it to its starting point.
function Path:close() end

--- Immutable column-major 4x4 transformation matrix.
---@class Kinematic.Matrix
---@operator mul(Kinematic.Matrix): Kinematic.Matrix
local Matrix = {}

--- Creates a matrix from sixteen column-major numbers, or the identity when omitted.
---@param columns? number[]
---@return Kinematic.Matrix
function k.mat4(columns) end

--- Returns this matrix multiplied by a translation matrix.
--- The translation must be a vec3; the original matrix is unchanged.
---@param value Kinematic.Value
---@return Kinematic.Matrix
function Matrix:translate(value) end

--- Returns this matrix multiplied by a scale matrix.
--- The scale must be a vec3; the original matrix is unchanged.
---@param value Kinematic.Value
---@return Kinematic.Matrix
function Matrix:scale(value) end

--- Returns this matrix multiplied by a quaternion rotation matrix.
--- The original matrix is unchanged.
---@param quaternion Kinematic.Value
---@return Kinematic.Matrix
function Matrix:rotate(quaternion) end

--- Immutable indexed triangle geometry used by 3D drawing.
---@class Kinematic.Mesh
--- Creates an immutable indexed triangle mesh with one-based indices.
--- Vertices are vec3 number arrays; optional normals, UVs, and colors must match the vertex count. Normals are generated when omitted.
---@param data {vertices:number[][],indices:integer[],normals?:number[][],uvs?:number[][],colors?:Kinematic.Value[]}
---@return Kinematic.Mesh
function k.mesh(data) end

--- Decoded image resource loaded from a project-relative path.
---@class Kinematic.Image

--- Font resource loaded from a project-relative path.
---@class Kinematic.Font

--- Image or mesh shader resource with typed uniform inputs.
---@class Kinematic.Shader

--- Live texture produced by a canvas or projection.
---@class Kinematic.Texture
--- Loads an image resource from a path relative to the project directory.
--- Use the returned handle as an image object source or in a drawing callback.
---@param path string
---@return Kinematic.Image
function k.load_image(path) end

--- Loads a font resource from a path relative to the project directory.
---@param path string
---@return Kinematic.Font
function k.load_font(path) end

--- Creates a 2D image shader from inline source or a project-relative path.
--- When both are supplied, the file path takes precedence.
---@param options {source?:string,path?:string}
---@return Kinematic.Shader
function k.image_shader(options) end

--- Creates a 3D mesh shader with a required fragment source and an optional vertex source.
--- Sources may be inline or project-relative files; file paths take precedence.
---@param options {fragment?:string,fragment_path?:string,vertex?:string,vertex_path?:string}
---@return Kinematic.Shader
function k.mesh_shader(options) end

--- Optional resource configuration shared by native object constructors.
---@class Kinematic.ResourceOptions
---@field source? Kinematic.Image|Kinematic.Texture Image resource for image objects, or live canvas texture for projection objects.
---@field font? Kinematic.Font Project font for Text2D, Text3D, or Code; LaTeX uses its mathematical fonts.
---@field shader? Kinematic.Shader Image or mesh shader resource.
---@field uniforms? table<string,Kinematic.TrackInput<boolean|number|Kinematic.Value>> Initial values or bindings for shader uniform tracks. Requires a shader. Omitted uniforms keep their GLSL defaults. Color matches GLSL vec3 (RGB, alpha ignored) or vec4 (RGBA).
---@field textures? table<string,Kinematic.Texture> Named live textures for image shaders; bindings require shader.
---@field resolution? integer[] Required width and height for additional canvases, each 1–8192 pixels.
---@field pixels_per_unit? number Image/projection pixels per local 3D unit; positive and finite, default 256.
---@field segments? integer Fixed sphere subdivision count, 3–256; default 32.
---@field shader_padding? number Extra image capture or mesh bounds padding; finite and nonnegative, default 0.

--- Reusable painting for 2D drawing and object styles.
---@alias Kinematic.Paint Kinematic.Color|Kinematic.Gradient

--- Inline linear paint accepted by Draw2D for existing scripts.
---@alias Kinematic.LegacyLinearPaint {from:number[],to:number[],colors:Kinematic.Color[]}

--- Immutable gradient created by one of the three gradient constructors.
---@class Kinematic.Gradient
local Gradient = {}

--- Animatable fill or stroke. Tweens involving a gradient switch at the ending keyframe.
---@class Kinematic.PaintTrack: Kinematic.Track<Kinematic.Paint>
---@field r Kinematic.Track<number> Red channel of the solid color.
---@field g Kinematic.Track<number> Green channel of the solid color.
---@field b Kinematic.Track<number> Blue channel of the solid color.
---@field a Kinematic.Track<number> Alpha channel of the solid color.
local PaintTrack = {}

--- Gradient stop written as {position, color}.
---@class Kinematic.GradientStop
---@field [1] number Position from 0 to 1.
---@field [2] Kinematic.Color Color at this position, including alpha.
local GradientStop = {}

--- Specify either colors or stops, with at least two entries.
---@class Kinematic.GradientOptions
---@field colors? Kinematic.Color[] Equally spaced colors.
---@field stops? Kinematic.GradientStop[] Stops with strictly increasing positions.
---@field tile? "clamp"|"repeat"|"mirror" Behavior outside the interval. Defaults to clamp.
local GradientOptions = {}

--- Linear gradient geometry in local coordinates.
---@class Kinematic.LinearGradientOptions: Kinematic.GradientOptions
---@field from Kinematic.Vec2|number[] Point corresponding to position 0.
---@field to Kinematic.Vec2|number[] Point corresponding to position 1.
local LinearGradientOptions = {}

--- Radial gradient geometry in local coordinates.
---@class Kinematic.RadialGradientOptions: Kinematic.GradientOptions
---@field center Kinematic.Vec2|number[] Point corresponding to position 0.
---@field radius number Positive, finite distance corresponding to position 1.
local RadialGradientOptions = {}

--- Sweep gradient geometry in local coordinates.
---@class Kinematic.SweepGradientOptions: Kinematic.GradientOptions
---@field center Kinematic.Vec2|number[] Center of the sweep.
---@field start_angle? number Starting angle in radians, clockwise from the positive X axis. Defaults to 0.
local SweepGradientOptions = {}

--- Creates a gradient along an axis in local coordinates.
---@param options Kinematic.LinearGradientOptions
---@return Kinematic.Gradient
function k.gradient_linear(options) end

--- Creates a gradient from a center outward in local coordinates.
---@param options Kinematic.RadialGradientOptions
---@return Kinematic.Gradient
function k.gradient_radial(options) end

--- Creates a gradient through one full clockwise turn in local coordinates.
---@param options Kinematic.SweepGradientOptions
---@return Kinematic.Gradient
function k.gradient_sweep(options) end

--- Local 2D drawing context available only during scripted draw callbacks.
---@class Kinematic.Draw2D
local Draw2D = {}

--- Saves the drawing transform and clip for a later :restore().
function Draw2D:save() end

--- Restores the most recently saved drawing state or closes a saved opacity layer.
function Draw2D:restore() end

--- Begins a composited layer with the supplied opacity.
--- Call :restore() to composite all drawings in that layer once.
---@param opacity number
function Draw2D:layer(opacity) end

--- Translates subsequent drawing operations in local coordinates.
---@param x number
---@param y number
function Draw2D:translate(x, y) end

--- Scales subsequent drawing operations on each axis.
---@param x number
---@param y number
function Draw2D:scale(x, y) end

--- Rotates subsequent drawing operations by an angle in radians.
---@param radians number
function Draw2D:rotate(radians) end

--- Intersects the current clip with a drawing path.
---@param path Kinematic.Path
function Draw2D:clip(path) end

--- Fills a path with a color or gradient paint.
---@param path Kinematic.Path
---@param paint Kinematic.Paint|Kinematic.LegacyLinearPaint
function Draw2D:fill(path, paint) end

--- Outlines a path with a color or gradient and a nonnegative width.
---@param path Kinematic.Path
---@param paint Kinematic.Paint|Kinematic.LegacyLinearPaint
---@param width number
function Draw2D:stroke(path, paint, width) end

--- Fills a rectangle in local coordinates with a color or gradient.
---@param x number
---@param y number
---@param width number
---@param height number
---@param paint Kinematic.Paint|Kinematic.LegacyLinearPaint
function Draw2D:rect(x, y, width, height, paint) end

--- Fills a circle in local coordinates with a color or gradient.
---@param x number
---@param y number
---@param radius number
---@param paint Kinematic.Paint|Kinematic.LegacyLinearPaint
function Draw2D:circle(x, y, radius, paint) end

--- Draws an image into the supplied local rectangle.
---@param image Kinematic.Image
---@param x number
---@param y number
---@param width number
---@param height number
function Draw2D:image(image, x, y, width, height) end

--- Draws text with its left baseline at (x, y), a size, paint, and optional font.
--- When omitted, a cached default system drawing font is used.
---@param text string
---@param x number
---@param y number
---@param size number
---@param paint Kinematic.Paint|Kinematic.LegacyLinearPaint
---@param font? Kinematic.Font
function Draw2D:text(text, x, y, size, paint, font) end

--- Draws a LaTeX math formula centered at (x, y), without dollar delimiters.
--- Formula layout is cached independently of size and paint. Explicit LaTeX colors override paint.
--- Invalid formulas raise a runtime error and discard the callback's drawing commands.
---@param text string
---@param x number
---@param y number
---@param size number
---@param paint Kinematic.Paint|Kinematic.LegacyLinearPaint
function Draw2D:latex(text, x, y, size, paint) end

--- Local 3D drawing context available only during scripted draw callbacks.
---@class Kinematic.Draw3D
local Draw3D = {}

--- Draws a mesh using the optional local transformation matrix.
--- Drawing callbacks must not mutate animation or simulation state.
---@param mesh Kinematic.Mesh
---@param matrix? Kinematic.Matrix
function Draw3D:mesh(mesh, matrix) end

--- Draws the same mesh at each local transformation matrix.
---@param mesh Kinematic.Mesh
---@param matrices Kinematic.Matrix[]
function Draw3D:instances(mesh, matrices) end

--- Returns a uniformly distributed number in [min, max).
--- Both bounds must be finite and min must be less than max.
---@param min number
---@param max number
---@return number
function Random:range(min, max) end

--- Returns a uniformly distributed integer in [min, max).
--- The minimum must be less than the exclusive maximum.
---@param min integer
---@param max integer
---@return integer
function Random:range_integer(min, max) end

--- Returns true with the supplied probability from 0 to 1 inclusive.
---@param probability number
---@return boolean
function Random:chance(probability) end

--- Returns a normally distributed number with the supplied mean and standard deviation.
---@param mean number
---@param deviation number
---@return number
function Random:normal(mean, deviation) end

--- Chooses one array entry, optionally using matching nonnegative weights.
--- Returns nil for an empty array, invalid weights, or all-zero weights.
---@generic T
---@param values T[]
---@param weights? number[]
---@return T?
function Random:choose(values, weights) end

--- Chooses up to amount distinct array entries without changing the input array.
---@generic T
---@param values T[]
---@param amount integer
---@return T[]
function Random:choose_multiple(values, amount) end

--- Randomly permutes the array in place and returns the same table.
---@generic T
---@param values T[]
---@return T[]
function Random:shuffle(values) end

--- Returns the middle point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:middle() end

--- Returns the top point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:top() end

--- Returns the bottom point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:bottom() end

--- Returns the left point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:left() end

--- Returns the right point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:right() end

--- Returns the top_left point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:top_left() end

--- Returns the bottom_right point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:bottom_right() end

--- Returns the top_right point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:top_right() end

--- Returns the bottom_left point of this rectangle as a vec2.
---@return Kinematic.Vec2
function Rect2:bottom_left() end

--- Returns this rectangle's width and height as a vec2.
---@return Kinematic.Vec2
function Rect2:size() end

--- Returns this box's minimum coordinates as a vec3.
---@return Kinematic.Vec3
function Rect3:position() end

--- Returns this box's width, height, and depth as a vec3.
---@return Kinematic.Vec3
function Rect3:size() end
