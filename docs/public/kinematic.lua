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

--- Returns the transformation matrix composed through the object hierarchy.
---@return Kinematic.Matrix
function Object:global_matrix() end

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

--- Immutable Vec2 value.
---@class Kinematic.Vec2
---@field x number The x component.
---@field y number The y component.
---@operator add(Kinematic.Vec2): Kinematic.Vec2
---@operator sub(Kinematic.Vec2): Kinematic.Vec2
---@operator mul(number): Kinematic.Vec2
---@operator div(number): Kinematic.Vec2
---@operator unm: Kinematic.Vec2
local Vec2 = {}

--- Interpolates between compatible values.
---@param other Kinematic.Vec2
---@param t number Interpolation factor.
---@return Kinematic.Vec2
function Vec2:lerp(other, t) end

--- Returns the dot product.
---@param other Kinematic.Vec2
---@return number
function Vec2:dot(other) end

--- Returns the vector magnitude.
---@return number
function Vec2:length() end

--- Returns a normalized value. Zero vectors remain zero.
---@return Kinematic.Vec2
function Vec2:normalized() end

--- Animatable Vec2 track.
---@class Kinematic.Vec2Track: Kinematic.Track<Kinematic.Vec2>
---@field x Kinematic.Track<number> Animatable x component.
---@field y Kinematic.Track<number> Animatable y component.
local Vec2Track = {}

--- Reads the current value of this track or scalar channel.
---@param self Kinematic.Vec2Track
---@return Kinematic.Vec2
function Vec2Track:get() end

--- Schedules a value or binding at the current timeline time.
--- A track or function supplies values in one direction until a later write or tween takes over.
--- Inside a signal, the input is sampled immediately and the write applies to that frame.
---@param self Kinematic.Vec2Track
---@param value Kinematic.TrackInput<Kinematic.Vec2>
function Vec2Track:set(value) end

--- Creates an animation toward a concrete absolute value.
--- Preparing the animation does not schedule it; call :play(duration, easing).
---@param self Kinematic.Vec2Track
---@param value Kinematic.Vec2
---@return Kinematic.Animation
function Vec2Track:to(value) end

--- Creates an animation adding a relative increment.
--- Repeated :play calls apply the increment at each scheduled start.
---@param self Kinematic.Vec2Track
---@param delta Kinematic.Vec2
---@return Kinematic.Animation
function Vec2Track:by(delta) end

--- Creates an animation with explicit start and finish values.
--- Both values must match the track type. Call :play to schedule it.
---@param self Kinematic.Vec2Track
---@param from Kinematic.Vec2
---@param to Kinematic.Vec2
---@return Kinematic.Animation
function Vec2Track:from(from, to) end

--- Schedules a callback receiving this track and the frame after scene evaluation.
--- Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.
---@param self Kinematic.Vec2Track
---@param callback fun(track:Kinematic.Vec2Track, frame:Kinematic.Frame)
---@return Kinematic.Signal
function Vec2Track:signal(callback) end

--- Follows an editable trajectory. Call :play to schedule it.
---@param trajectory Kinematic.Trajectory
---@return Kinematic.Animation
function Vec2Track:along(trajectory) end

--- Immutable Vec3 value.
---@class Kinematic.Vec3
---@field x number The x component.
---@field y number The y component.
---@field z number The z component.
---@operator add(Kinematic.Vec3): Kinematic.Vec3
---@operator sub(Kinematic.Vec3): Kinematic.Vec3
---@operator mul(number): Kinematic.Vec3
---@operator div(number): Kinematic.Vec3
---@operator unm: Kinematic.Vec3
local Vec3 = {}

--- Interpolates between compatible values.
---@param other Kinematic.Vec3
---@param t number Interpolation factor.
---@return Kinematic.Vec3
function Vec3:lerp(other, t) end

--- Returns the dot product.
---@param other Kinematic.Vec3
---@return number
function Vec3:dot(other) end

--- Returns the vector magnitude.
---@return number
function Vec3:length() end

--- Returns a normalized value. Zero vectors remain zero.
---@return Kinematic.Vec3
function Vec3:normalized() end

--- Returns the cross product.
---@param other Kinematic.Vec3
---@return Kinematic.Vec3
function Vec3:cross(other) end

--- Animatable Vec3 track.
---@class Kinematic.Vec3Track: Kinematic.Track<Kinematic.Vec3>
---@field x Kinematic.Track<number> Animatable x component.
---@field y Kinematic.Track<number> Animatable y component.
---@field z Kinematic.Track<number> Animatable z component.
local Vec3Track = {}

--- Reads the current value of this track or scalar channel.
---@param self Kinematic.Vec3Track
---@return Kinematic.Vec3
function Vec3Track:get() end

--- Schedules a value or binding at the current timeline time.
--- A track or function supplies values in one direction until a later write or tween takes over.
--- Inside a signal, the input is sampled immediately and the write applies to that frame.
---@param self Kinematic.Vec3Track
---@param value Kinematic.TrackInput<Kinematic.Vec3>
function Vec3Track:set(value) end

--- Creates an animation toward a concrete absolute value.
--- Preparing the animation does not schedule it; call :play(duration, easing).
---@param self Kinematic.Vec3Track
---@param value Kinematic.Vec3
---@return Kinematic.Animation
function Vec3Track:to(value) end

--- Creates an animation adding a relative increment.
--- Repeated :play calls apply the increment at each scheduled start.
---@param self Kinematic.Vec3Track
---@param delta Kinematic.Vec3
---@return Kinematic.Animation
function Vec3Track:by(delta) end

--- Creates an animation with explicit start and finish values.
--- Both values must match the track type. Call :play to schedule it.
---@param self Kinematic.Vec3Track
---@param from Kinematic.Vec3
---@param to Kinematic.Vec3
---@return Kinematic.Animation
function Vec3Track:from(from, to) end

--- Schedules a callback receiving this track and the frame after scene evaluation.
--- Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.
---@param self Kinematic.Vec3Track
---@param callback fun(track:Kinematic.Vec3Track, frame:Kinematic.Frame)
---@return Kinematic.Signal
function Vec3Track:signal(callback) end


--- Immutable Color value.
---@class Kinematic.Color
---@field r number The r component.
---@field g number The g component.
---@field b number The b component.
---@field a number The a component.
---@operator add(Kinematic.Color): Kinematic.Color
---@operator sub(Kinematic.Color): Kinematic.Color
---@operator mul(number): Kinematic.Color
---@operator div(number): Kinematic.Color
---@operator unm: Kinematic.Color
local Color = {}

--- Interpolates between compatible values.
---@param other Kinematic.Color
---@param t number Interpolation factor.
---@return Kinematic.Color
function Color:lerp(other, t) end

--- Returns a copy with the r channel replaced.
---@param value number Channel value from 0 to 1.
---@return Kinematic.Color
function Color:set_r(value) end

--- Returns a copy with the g channel replaced.
---@param value number Channel value from 0 to 1.
---@return Kinematic.Color
function Color:set_g(value) end

--- Returns a copy with the b channel replaced.
---@param value number Channel value from 0 to 1.
---@return Kinematic.Color
function Color:set_b(value) end

--- Returns a copy with the a channel replaced.
---@param value number Channel value from 0 to 1.
---@return Kinematic.Color
function Color:set_a(value) end

--- Animatable Color track.
---@class Kinematic.ColorTrack: Kinematic.Track<Kinematic.Color>
---@field r Kinematic.Track<number> Animatable r component.
---@field g Kinematic.Track<number> Animatable g component.
---@field b Kinematic.Track<number> Animatable b component.
---@field a Kinematic.Track<number> Animatable a component.
local ColorTrack = {}

--- Reads the current value of this track or scalar channel.
---@param self Kinematic.ColorTrack
---@return Kinematic.Color
function ColorTrack:get() end

--- Schedules a value or binding at the current timeline time.
--- A track or function supplies values in one direction until a later write or tween takes over.
--- Inside a signal, the input is sampled immediately and the write applies to that frame.
---@param self Kinematic.ColorTrack
---@param value Kinematic.TrackInput<Kinematic.Color>
function ColorTrack:set(value) end

--- Creates an animation toward a concrete absolute value.
--- Preparing the animation does not schedule it; call :play(duration, easing).
---@param self Kinematic.ColorTrack
---@param value Kinematic.Color
---@return Kinematic.Animation
function ColorTrack:to(value) end

--- Creates an animation adding a relative increment.
--- Repeated :play calls apply the increment at each scheduled start.
---@param self Kinematic.ColorTrack
---@param delta Kinematic.Color
---@return Kinematic.Animation
function ColorTrack:by(delta) end

--- Creates an animation with explicit start and finish values.
--- Both values must match the track type. Call :play to schedule it.
---@param self Kinematic.ColorTrack
---@param from Kinematic.Color
---@param to Kinematic.Color
---@return Kinematic.Animation
function ColorTrack:from(from, to) end

--- Schedules a callback receiving this track and the frame after scene evaluation.
--- Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.
---@param self Kinematic.ColorTrack
---@param callback fun(track:Kinematic.ColorTrack, frame:Kinematic.Frame)
---@return Kinematic.Signal
function ColorTrack:signal(callback) end


--- Immutable Quaternion value.
---@class Kinematic.Quaternion
---@field x number The x component.
---@field y number The y component.
---@field z number The z component.
---@field w number The w component.
---@operator mul(Kinematic.Quaternion): Kinematic.Quaternion
---@operator mul(Kinematic.Vec3): Kinematic.Vec3
local Quaternion = {}

--- Interpolates between compatible values.
---@param other Kinematic.Quaternion
---@param t number Interpolation factor.
---@return Kinematic.Quaternion
function Quaternion:lerp(other, t) end

--- Returns a normalized value. Zero vectors remain zero.
---@return Kinematic.Quaternion
function Quaternion:normalized() end

--- Animatable Quaternion track.
---@class Kinematic.QuaternionTrack: Kinematic.Track<Kinematic.Quaternion>
local QuaternionTrack = {}

--- Reads the current value of this track or scalar channel.
---@param self Kinematic.QuaternionTrack
---@return Kinematic.Quaternion
function QuaternionTrack:get() end

--- Schedules a value or binding at the current timeline time.
--- A track or function supplies values in one direction until a later write or tween takes over.
--- Inside a signal, the input is sampled immediately and the write applies to that frame.
---@param self Kinematic.QuaternionTrack
---@param value Kinematic.TrackInput<Kinematic.Quaternion>
function QuaternionTrack:set(value) end

--- Creates an animation toward a concrete absolute value.
--- Preparing the animation does not schedule it; call :play(duration, easing).
---@param self Kinematic.QuaternionTrack
---@param value Kinematic.Quaternion
---@return Kinematic.Animation
function QuaternionTrack:to(value) end

--- Creates an animation adding a relative increment.
--- Repeated :play calls apply the increment at each scheduled start.
---@param self Kinematic.QuaternionTrack
---@param delta Kinematic.Quaternion
---@return Kinematic.Animation
function QuaternionTrack:by(delta) end

--- Creates an animation with explicit start and finish values.
--- Both values must match the track type. Call :play to schedule it.
---@param self Kinematic.QuaternionTrack
---@param from Kinematic.Quaternion
---@param to Kinematic.Quaternion
---@return Kinematic.Animation
function QuaternionTrack:from(from, to) end

--- Schedules a callback receiving this track and the frame after scene evaluation.
--- Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.
---@param self Kinematic.QuaternionTrack
---@param callback fun(track:Kinematic.QuaternionTrack, frame:Kinematic.Frame)
---@return Kinematic.Signal
function QuaternionTrack:signal(callback) end

--- Creates a quaternion rotation preserving full turns. Call :play to schedule it.
---@param axis Kinematic.Vec3
---@param radians number
---@return Kinematic.Animation
function QuaternionTrack:rotate(axis, radians) end

--- Immutable Quad value.
---@class Kinematic.Quad
---@field a number The a component.
---@field b number The b component.
---@field c number The c component.
---@field d number The d component.
---@operator mul(number): Kinematic.Quad
---@operator div(number): Kinematic.Quad
---@operator unm: Kinematic.Quad
local Quad = {}

--- Interpolates between compatible values.
---@param other Kinematic.Quad
---@param t number Interpolation factor.
---@return Kinematic.Quad
function Quad:lerp(other, t) end

--- Animatable Quad track.
---@class Kinematic.QuadTrack: Kinematic.Track<Kinematic.Quad>
---@field a Kinematic.Track<number> Animatable a component.
---@field b Kinematic.Track<number> Animatable b component.
---@field c Kinematic.Track<number> Animatable c component.
---@field d Kinematic.Track<number> Animatable d component.
local QuadTrack = {}

--- Reads the current value of this track or scalar channel.
---@param self Kinematic.QuadTrack
---@return Kinematic.Quad
function QuadTrack:get() end

--- Schedules a value or binding at the current timeline time.
--- A track or function supplies values in one direction until a later write or tween takes over.
--- Inside a signal, the input is sampled immediately and the write applies to that frame.
---@param self Kinematic.QuadTrack
---@param value Kinematic.TrackInput<Kinematic.Quad>
function QuadTrack:set(value) end

--- Creates an animation toward a concrete absolute value.
--- Preparing the animation does not schedule it; call :play(duration, easing).
---@param self Kinematic.QuadTrack
---@param value Kinematic.Quad
---@return Kinematic.Animation
function QuadTrack:to(value) end

--- Creates an animation adding a relative increment.
--- Repeated :play calls apply the increment at each scheduled start.
---@param self Kinematic.QuadTrack
---@param delta Kinematic.Quad
---@return Kinematic.Animation
function QuadTrack:by(delta) end

--- Creates an animation with explicit start and finish values.
--- Both values must match the track type. Call :play to schedule it.
---@param self Kinematic.QuadTrack
---@param from Kinematic.Quad
---@param to Kinematic.Quad
---@return Kinematic.Animation
function QuadTrack:from(from, to) end

--- Schedules a callback receiving this track and the frame after scene evaluation.
--- Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.
---@param self Kinematic.QuadTrack
---@param callback fun(track:Kinematic.QuadTrack, frame:Kinematic.Frame)
---@return Kinematic.Signal
function QuadTrack:signal(callback) end


--- Easing curve names accepted by Animation:play. The default is "cubic_in_out".
---@alias Kinematic.Easing "linear"|"quad_in"|"quad_out"|"quad_in_out"|"cubic_in"|"cubic_out"|"cubic_in_out"|"quart_in"|"quart_out"|"quart_in_out"|"quint_in"|"quint_out"|"quint_in_out"|"sine_in"|"sine_out"|"sine_in_out"|"expo_in"|"expo_out"|"expo_in_out"|"circ_in"|"circ_out"|"circ_in_out"|"back_in"|"back_out"|"back_in_out"|"elastic_in"|"elastic_out"|"elastic_in_out"|"bounce_in"|"bounce_out"|"bounce_in_out"

--- Shared spatial queries for compatible objects.
---@class Kinematic.Spatial2D: Kinematic.Object
local Spatial2D = {}

--- Returns the local bounding box dimensions as a vector.
---@return Kinematic.Value
function Spatial2D:box_size() end

--- Returns the position composed through the object hierarchy.
---@return Kinematic.Value
function Spatial2D:global_position() end

--- Returns the scale composed through the object hierarchy.
---@return Kinematic.Value
function Spatial2D:global_scale() end

--- Returns the rotation composed through the object hierarchy.
--- The result is radians for a 2D object or a quaternion for a 3D object.
---@return Kinematic.Value|number
function Spatial2D:global_rotation() end

--- Returns opacity composed through the hierarchy. Requires a 2D object.
---@return number
function Spatial2D:global_opacity() end

--- Returns the local bounds at the evaluated time; also used by the engine.
---@return Kinematic.Rect2
function Spatial2D:on_bounds() end

--- Returns the middle anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:middle() end

--- Returns the local position that places the middle anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:middle_to(position) end

--- Returns the left anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:left() end

--- Returns the local position that places the left anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:left_to(position) end

--- Returns the right anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:right() end

--- Returns the local position that places the right anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:right_to(position) end

--- Returns the top anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:top() end

--- Returns the local position that places the top anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:top_to(position) end

--- Returns the bottom anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:bottom() end

--- Returns the local position that places the bottom anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:bottom_to(position) end

--- Returns the top_left anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:top_left() end

--- Returns the local position that places the top_left anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:top_left_to(position) end

--- Returns the top_right anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:top_right() end

--- Returns the local position that places the top_right anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:top_right_to(position) end

--- Returns the bottom_left anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:bottom_left() end

--- Returns the local position that places the bottom_left anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:bottom_left_to(position) end

--- Returns the bottom_right anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial2D:bottom_right() end

--- Returns the local position that places the bottom_right anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial2D:bottom_right_to(position) end

--- Shared spatial queries for compatible objects.
---@class Kinematic.Spatial3D: Kinematic.Object
local Spatial3D = {}

--- Returns the local bounding box dimensions as a vector.
---@return Kinematic.Value
function Spatial3D:box_size() end

--- Returns the position composed through the object hierarchy.
---@return Kinematic.Value
function Spatial3D:global_position() end

--- Returns the scale composed through the object hierarchy.
---@return Kinematic.Value
function Spatial3D:global_scale() end

--- Returns the rotation composed through the object hierarchy.
--- The result is radians for a 2D object or a quaternion for a 3D object.
---@return Kinematic.Value|number
function Spatial3D:global_rotation() end

--- Returns the local bounds at the evaluated time; also used by the engine.
---@return Kinematic.Rect3
function Spatial3D:on_bounds() end

--- Returns the middle anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:middle() end

--- Returns the local position that places the middle anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:middle_to(position) end

--- Returns the left anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:left() end

--- Returns the local position that places the left anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:left_to(position) end

--- Returns the right anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:right() end

--- Returns the local position that places the right anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:right_to(position) end

--- Returns the top anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top() end

--- Returns the local position that places the top anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_to(position) end

--- Returns the bottom anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom() end

--- Returns the local position that places the bottom anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_to(position) end

--- Returns the top_left anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_left() end

--- Returns the local position that places the top_left anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_left_to(position) end

--- Returns the top_right anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_right() end

--- Returns the local position that places the top_right anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_right_to(position) end

--- Returns the bottom_left anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_left() end

--- Returns the local position that places the bottom_left anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_left_to(position) end

--- Returns the bottom_right anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_right() end

--- Returns the local position that places the bottom_right anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_right_to(position) end

--- Returns the front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:front() end

--- Returns the local position that places the front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:front_to(position) end

--- Returns the back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:back() end

--- Returns the local position that places the back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:back_to(position) end

--- Returns the left_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:left_front() end

--- Returns the local position that places the left_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:left_front_to(position) end

--- Returns the right_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:right_front() end

--- Returns the local position that places the right_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:right_front_to(position) end

--- Returns the top_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_front() end

--- Returns the local position that places the top_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_front_to(position) end

--- Returns the bottom_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_front() end

--- Returns the local position that places the bottom_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_front_to(position) end

--- Returns the top_left_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_left_front() end

--- Returns the local position that places the top_left_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_left_front_to(position) end

--- Returns the top_right_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_right_front() end

--- Returns the local position that places the top_right_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_right_front_to(position) end

--- Returns the bottom_left_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_left_front() end

--- Returns the local position that places the bottom_left_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_left_front_to(position) end

--- Returns the bottom_right_front anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_right_front() end

--- Returns the local position that places the bottom_right_front anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_right_front_to(position) end

--- Returns the left_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:left_back() end

--- Returns the local position that places the left_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:left_back_to(position) end

--- Returns the right_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:right_back() end

--- Returns the local position that places the right_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:right_back_to(position) end

--- Returns the top_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_back() end

--- Returns the local position that places the top_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_back_to(position) end

--- Returns the bottom_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_back() end

--- Returns the local position that places the bottom_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_back_to(position) end

--- Returns the top_left_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_left_back() end

--- Returns the local position that places the top_left_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_left_back_to(position) end

--- Returns the top_right_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_right_back() end

--- Returns the local position that places the top_right_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:top_right_back_to(position) end

--- Returns the bottom_left_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_left_back() end

--- Returns the local position that places the bottom_left_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_left_back_to(position) end

--- Returns the bottom_right_back anchor of the bounding box in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_right_back() end

--- Returns the local position that places the bottom_right_back anchor at position.
---@param position Kinematic.Value Target position in parent coordinates.
---@return Kinematic.Value
function Spatial3D:bottom_right_back_to(position) end

--- Built-in circular scene object.
---@class Kinematic.Circle: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Circle, callback:fun(object:Kinematic.Circle, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field radius Kinematic.Track<number> Radius in local coordinates. Default: 128. Minimum: 0.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Circle = {}

--- Initial track values and resources for circle.
---@class Kinematic.CircleOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field radius? Kinematic.TrackInput<number> Radius in local coordinates. Default: 128. Minimum: 0.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in circular scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.CircleOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Circle
function k.circle(options) end

--- Built-in elliptical scene object.
---@class Kinematic.Ellipse: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Ellipse, callback:fun(object:Kinematic.Ellipse, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field radius Kinematic.Vec2Track Horizontal and vertical radii in local coordinates. Default: [128, 64].
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Ellipse = {}

--- Initial track values and resources for ellipse.
---@class Kinematic.EllipseOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field radius? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Horizontal and vertical radii in local coordinates. Default: [128, 64].
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in elliptical scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.EllipseOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Ellipse
function k.ellipse(options) end

--- Built-in rectangular scene object.
---@class Kinematic.Panel: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Panel, callback:fun(object:Kinematic.Panel, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [256, 256].
---@field round Kinematic.QuadTrack Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left. Default: [0, 0, 0, 0].
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Panel = {}

--- Initial track values and resources for panel.
---@class Kinematic.PanelOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [256, 256].
---@field round? Kinematic.TrackInput<Kinematic.Quad>|{a?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,c?:Kinematic.TrackInput<number>,d?:Kinematic.TrackInput<number>} Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left. Default: [0, 0, 0, 0].
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in rectangular scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PanelOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Panel
function k.panel(options) end

--- Built-in triangle scene object with an independently animatable apex.
---@class Kinematic.Triangle: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Triangle, callback:fun(object:Kinematic.Triangle, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Base width and height in local coordinates. Default: [256, 256].
---@field apex Kinematic.Track<number> Horizontal apex position from left (0) to right (1). Default: 0.5. Minimum: 0. Maximum: 1.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Triangle = {}

--- Initial track values and resources for triangle.
---@class Kinematic.TriangleOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Base width and height in local coordinates. Default: [256, 256].
---@field apex? Kinematic.TrackInput<number> Horizontal apex position from left (0) to right (1). Default: 0.5. Minimum: 0. Maximum: 1.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in triangle scene object with an independently animatable apex.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.TriangleOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Triangle
function k.triangle(options) end

--- Built-in regular polygon scene object.
---@class Kinematic.RegularPolygon2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.RegularPolygon2D, callback:fun(object:Kinematic.RegularPolygon2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [256, 256].
---@field sides Kinematic.Track<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local RegularPolygon2D = {}

--- Initial track values and resources for regular_polygon_2d.
---@class Kinematic.RegularPolygon2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [256, 256].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in regular polygon scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.RegularPolygon2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.RegularPolygon2D
function k.regular_polygon_2d(options) end

--- Built-in line scene object with independently animatable arrowheads.
---@class Kinematic.Line2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Line2D, callback:fun(object:Kinematic.Line2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field from Kinematic.Vec2Track Starting point in local coordinates. Default: [-128, 0].
---@field to Kinematic.Vec2Track Ending point in local coordinates. Default: [128, 0].
---@field thickness Kinematic.Track<number> Width of the line body. Default: 8. Minimum: 0.
---@field from_arrow_size Kinematic.Track<number> Size of the arrowhead at the starting point. Default: 0. Minimum: 0.
---@field to_arrow_size Kinematic.Track<number> Size of the arrowhead at the ending point. Default: 0. Minimum: 0.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Line2D = {}

--- Initial track values and resources for line_2d.
---@class Kinematic.Line2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field from? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Starting point in local coordinates. Default: [-128, 0].
---@field to? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Ending point in local coordinates. Default: [128, 0].
---@field thickness? Kinematic.TrackInput<number> Width of the line body. Default: 8. Minimum: 0.
---@field from_arrow_size? Kinematic.TrackInput<number> Size of the arrowhead at the starting point. Default: 0. Minimum: 0.
---@field to_arrow_size? Kinematic.TrackInput<number> Size of the arrowhead at the ending point. Default: 0. Minimum: 0.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in line scene object with independently animatable arrowheads.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Line2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Line2D
function k.line_2d(options) end

--- Image drawn inside a styled rectangular shape.
---@class Kinematic.Image2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Image2D, callback:fun(object:Kinematic.Image2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [256, 256].
---@field round Kinematic.QuadTrack Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left. Default: [0, 0, 0, 0].
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [0.0, 0.0, 0.0, 0.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Image2D = {}

--- Samples a 2D or 3D image object at a local vec2 position and returns its color.
--- Requires an image source on the object.
---@param position Kinematic.Vec2
---@return Kinematic.Color
function Image2D:get_pixel_color(position) end

--- Initial track values and resources for image_2d.
---@class Kinematic.Image2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [256, 256].
---@field round? Kinematic.TrackInput<Kinematic.Quad>|{a?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,c?:Kinematic.TrackInput<number>,d?:Kinematic.TrackInput<number>} Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left. Default: [0, 0, 0, 0].
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [0.0, 0.0, 0.0, 0.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Image drawn inside a styled rectangular shape.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Image2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Image2D
function k.image_2d(options) end

--- Built-in 2D code object with syntax coloring, animated edits, and emphasis.
--- 
--- ```lua
--- local code = k.world_2d():add(k.code {language = "python", code = "print(42)"})
--- code:append("print(100)"):play(1)
--- ```
---@class Kinematic.Code: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Code, callback:fun(object:Kinematic.Code, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field code Kinematic.Track<string> Code displayed by the object, preserving indentation. Default: "".
---@field size Kinematic.Track<number> Font size in logical canvas units. Default: 36. Minimum: 0.
---@field line_spacing Kinematic.Track<number> Line spacing as a multiple of the font's natural spacing. Default: 1. Minimum: 0.1.
---@field tab_size Kinematic.Track<integer> Number of visual columns between tab stops. Default: 4. Minimum: 1. Maximum: 16.
---@field language Kinematic.Track<'lua'|'plain'|'javascript'|'typescript'|'jsx'|'tsx'|'html'|'css'|'scss'|'python'|'c'|'cpp'|'csharp'|'java'|'rust'|'go'|'php'|'ruby'|'swift'|'kotlin'|'dart'|'bash'|'powershell'|'sql'|'r'|'json'|'jsonc'|'yaml'|'toml'|'xml'|'ini'|'markdown'|'latex'|'dockerfile'|'makefile'|'cmake'|'glsl'|'hlsl'|'wgsl'> Syntax language, defaulting to plain. Web: javascript, typescript, jsx, tsx, html, css, scss. General: python, c, cpp, csharp, java, rust, go, php, ruby, swift, kotlin, dart. Scripts and data: bash, powershell, sql, r. Configuration: json, jsonc, yaml, toml, xml, ini. Documents: markdown, latex. Build: dockerfile, makefile, cmake. Shaders: glsl, hlsl, wgsl. Default: "plain".
---@field keyword_color Kinematic.ColorTrack Color of keywords, types, and language-specific declarations. Default: [0.78, 0.47, 0.87, 1].
---@field string_color Kinematic.ColorTrack Color of string literals and quoted values. Default: [0.6, 0.76, 0.47, 1].
---@field number_color Kinematic.ColorTrack Color of numeric literals. Default: [0.82, 0.6, 0.4, 1].
---@field comment_color Kinematic.ColorTrack Color of line and long bracket comments. Default: [0.45, 0.51, 0.56, 1].
---@field operator_color Kinematic.ColorTrack Color of operators and punctuation. Default: [0.34, 0.71, 0.76, 1].
---@field highlight_color Kinematic.ColorTrack Background color of highlighted code ranges. Default: [0.3, 0.55, 1, 0.3].
---@field dim_opacity Kinematic.Track<number> Opacity multiplier for text outside the selection. Default: 0.25. Minimum: 0. Maximum: 1.
---@field selection Kinematic.Track<Kinematic.CodeRange[]> Selected half-open ranges, using one-based Unicode line and column positions. Default: [] (1.00).
---@field highlights Kinematic.Track<Kinematic.CodeRange[]> Ranges marked with a colored background, independent of selection. Default: [] (1.00).
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Code = {}

--- Appends code on a new last line. Adds a line break when needed and fades in the entire addition, preserving existing tokens.
--- 
--- ```lua
--- code:append('print(value)'):play(1)
--- ```
---@param text string
---@return Kinematic.Animation
function Code:append(text) end

--- Prepends code on a new first line. Adds a line break when needed and fades in the entire addition, preserving existing tokens.
--- 
--- ```lua
--- code:prepend('local value = 42'):play(1)
--- ```
---@param text string
---@return Kinematic.Animation
function Code:prepend(text) end

--- Alias of prepend, adding code on a new first line with a fade.
--- 
--- ```lua
--- code:prepand('local value = 42'):play(1)
--- ```
---@param text string
---@return Kinematic.Animation
function Code:prepand(text) end

--- Selects characters on one line: word(line, column, length). Line and column start at 1. Omit length to select through the end of the line. The result can be passed to select, highlight, replace, or erase.
--- 
--- ```lua
--- -- Three characters starting at column 3 of line 1.
--- code:select(code:word(1, 3, 3)):play(1)
--- -- Column 3 through the end of line 1.
--- code:highlight(code:word(1, 3)):play(1)
--- ```
---@param line integer
---@param column integer
---@param length integer|nil
---@return Kinematic.CodeRange
function Code:word(line, column, length) end

--- Selects whole lines: lines(first, last). Both line numbers start at 1 and are included. Omit last to select one line. The result can be passed to select, highlight, replace, or erase.
--- 
--- ```lua
--- code:select(code:lines(1, 3)):play(1)
--- code:highlight(code:lines(2)):play(1)
--- code:select({code:find('1'), code:find_all('oi'), code:lines(1)}):play(1)
--- ```
---@param first integer
---@param last integer|nil
---@return Kinematic.CodeRange
function Code:lines(first, last) end

--- Moves matching characters and fades inserted or removed characters. Group matches whole words and individual symbols instead. Default: false. Preparing leaves the timeline unchanged.
--- 
--- ```lua
--- code:morph('local value = 42\nprint(value)'):play(1)
--- ```
---@param text string
---@param group boolean?
---@return Kinematic.Animation
function Code:morph(text, group) end

--- Crossfades the current code into a new block.
--- 
--- ```lua
--- code:fade('print(42)'):play(1)
--- ```
---@param text string
---@return Kinematic.Animation
function Code:fade(text) end

--- Inserts text at a one-based {line, column} position. Affected tokens fade as whole words; intact tokens keep their identity. Use morph for letter matching. Columns count Unicode characters, including each tab as one character. The position is checked against the code at each play.
--- 
--- ```lua
--- -- Inserts before the first character of the second line.
--- code:insert({2, 1}, '-- Result.\n'):play(1)
--- ```
---@param position Kinematic.CodePosition
---@param text string
---@return Kinematic.Animation
function Code:insert(position, text) end

--- Replaces one or several text intervals with the same text. Use find, find_all, word, or lines to choose the intervals; their results can be mixed in a list. Changed tokens fade as whole words. Edits use the code at play time. Overlapping intervals or a missing single search result raise an error.
--- 
--- ```lua
--- -- Replaces the first occurrence.
--- code:replace(code:find('value'), 'answer'):play(1)
--- -- Replaces every occurrence of either name.
--- code:replace({code:find_all('foo'), code:find_all('bar')}, 'value'):play(1)
--- ```
---@param ranges Kinematic.CodeRanges|nil
---@param text string
---@return Kinematic.Animation
function Code:replace(ranges, text) end

--- Erases the text chosen by find, find_all, word, or lines. Accepts one interval or a list mixing their results. Changed tokens fade as whole words. Overlapping intervals or a missing single search result raise an error. Use remove to remove the scene object.
--- 
--- ```lua
--- -- Removes the first line.
--- code:erase(code:lines(1)):play(1)
--- -- Removes every occurrence.
--- code:erase(code:find_all('debug')):play(1)
--- ```
---@param ranges Kinematic.CodeRanges|nil
---@return Kinematic.Animation
function Code:erase(ranges) end

--- Dims the text outside the chosen intervals, preserving syntax colors. Choose text with find, find_all, word, or lines, and optionally mix their results in a list. Nil or {} restores all text. Missing searches inside a list are ignored. Intervals keep their coordinates after edits.
--- 
--- ```lua
--- code:select(code:find_all('value')):play(1)
--- -- Combines searches and a complete line.
--- code:select({code:find('1'), code:find_all('oi'), code:lines(1)}):play(1)
--- code:select(nil):play(1)
--- ```
---@param ranges Kinematic.CodeRanges|nil
---@return Kinematic.Animation
function Code:select(ranges) end

--- Marks the chosen text with highlight_color. Choose text with find, find_all, word, or lines, and optionally mix their results in a list. Nil or {} removes the backgrounds. Missing searches inside a list are ignored. Included in exports. Intervals keep their coordinates after edits.
--- 
--- ```lua
--- code:highlight(code:find_all('value')):play(1)
--- code:to {highlight_color = k.color('#FFCC0066')}:play(1)
--- code:highlight({}):play(1)
--- ```
---@param ranges Kinematic.CodeRanges|nil
---@return Kinematic.Animation
function Code:highlight(ranges) end

--- Finds the first literal occurrence in the code at the current scene time. Match_case and match_whole_word default to false. Whole words use letters, digits, and underscores; adjacent punctuation is allowed. Returns a CodeRange to pass to select, highlight, replace, or erase, or nil when absent. The result is a fixed range, not a live query.
--- 
--- ```lua
--- local range = code:find('value')
--- if range then
--- code:replace(range, 'answer'):play(1)
--- end
--- ```
---@param text string
---@param match_case boolean?
---@param match_whole_word boolean?
---@return Kinematic.CodeRange?
function Code:find(text, match_case, match_whole_word) end

--- Finds all non-overlapping literal occurrences at the current scene time. Match_case and match_whole_word default to false. Whole words use letters, digits, and underscores; adjacent punctuation is allowed. Returns an empty list when absent. Returned coordinates do not follow later edits.
--- 
--- ```lua
--- code:highlight(code:find_all('value')):play(1)
--- ```
---@param text string
---@param match_case boolean?
---@param match_whole_word boolean?
---@return Kinematic.CodeRange[]
function Code:find_all(text, match_case, match_whole_word) end

--- Initial track values and resources for code.
---@class Kinematic.CodeOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field code? Kinematic.TrackInput<string> Code displayed by the object, preserving indentation. Default: "".
---@field size? Kinematic.TrackInput<number> Font size in logical canvas units. Default: 36. Minimum: 0.
---@field line_spacing? Kinematic.TrackInput<number> Line spacing as a multiple of the font's natural spacing. Default: 1. Minimum: 0.1.
---@field tab_size? Kinematic.TrackInput<integer> Number of visual columns between tab stops. Default: 4. Minimum: 1. Maximum: 16.
---@field language? Kinematic.TrackInput<'lua'|'plain'|'javascript'|'typescript'|'jsx'|'tsx'|'html'|'css'|'scss'|'python'|'c'|'cpp'|'csharp'|'java'|'rust'|'go'|'php'|'ruby'|'swift'|'kotlin'|'dart'|'bash'|'powershell'|'sql'|'r'|'json'|'jsonc'|'yaml'|'toml'|'xml'|'ini'|'markdown'|'latex'|'dockerfile'|'makefile'|'cmake'|'glsl'|'hlsl'|'wgsl'> Syntax language, defaulting to plain. Web: javascript, typescript, jsx, tsx, html, css, scss. General: python, c, cpp, csharp, java, rust, go, php, ruby, swift, kotlin, dart. Scripts and data: bash, powershell, sql, r. Configuration: json, jsonc, yaml, toml, xml, ini. Documents: markdown, latex. Build: dockerfile, makefile, cmake. Shaders: glsl, hlsl, wgsl. Default: "plain".
---@field keyword_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of keywords, types, and language-specific declarations. Default: [0.78, 0.47, 0.87, 1].
---@field string_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of string literals and quoted values. Default: [0.6, 0.76, 0.47, 1].
---@field number_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of numeric literals. Default: [0.82, 0.6, 0.4, 1].
---@field comment_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of line and long bracket comments. Default: [0.45, 0.51, 0.56, 1].
---@field operator_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of operators and punctuation. Default: [0.34, 0.71, 0.76, 1].
---@field highlight_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Background color of highlighted code ranges. Default: [0.3, 0.55, 1, 0.3].
---@field dim_opacity? Kinematic.TrackInput<number> Opacity multiplier for text outside the selection. Default: 0.25. Minimum: 0. Maximum: 1.
---@field selection? Kinematic.TrackInput<Kinematic.CodeRange[]> Selected half-open ranges, using one-based Unicode line and column positions. Default: [] (1.00).
---@field highlights? Kinematic.TrackInput<Kinematic.CodeRange[]> Ranges marked with a colored background, independent of selection. Default: [] (1.00).
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in 2D code object with syntax coloring, animated edits, and emphasis.
--- 
--- ```lua
--- local code = k.world_2d():add(k.code {language = "python", code = "print(42)"})
--- code:append("print(100)"):play(1)
--- ```
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.CodeOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Code
function k.code(options) end

--- Built-in text scene object.
---@class Kinematic.Text2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Text2D, callback:fun(object:Kinematic.Text2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field text Kinematic.Track<string> Text displayed by the object. Default: "Text!".
---@field size Kinematic.Track<number> Font size in logical canvas units. Default: 64. Minimum: 0.
---@field align Kinematic.Track<number> Horizontal line alignment from `-1` left to `1` right. Default: 0. Minimum: -1. Maximum: 1.
---@field thickness Kinematic.Track<number> Extra glyph thickness in logical canvas units. Default: 0. Minimum: 0.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Text2D = {}

--- Moves matching glyphs and fades added or removed glyphs.
--- Group matches whole words and individual symbols instead. Default: false.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@param group boolean?
---@return Kinematic.Animation
function Text2D:morph(text, group) end

--- Crossfades the current text into the new text.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@return Kinematic.Animation
function Text2D:fade(text) end

--- Initial track values and resources for text_2d.
---@class Kinematic.Text2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field text? Kinematic.TrackInput<string> Text displayed by the object. Default: "Text!".
---@field size? Kinematic.TrackInput<number> Font size in logical canvas units. Default: 64. Minimum: 0.
---@field align? Kinematic.TrackInput<number> Horizontal line alignment from `-1` left to `1` right. Default: 0. Minimum: -1. Maximum: 1.
---@field thickness? Kinematic.TrackInput<number> Extra glyph thickness in logical canvas units. Default: 0. Minimum: 0.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in text scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Text2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Text2D
function k.text_2d(options) end

--- Built-in LaTeX math scene object, rendered with embedded KaTeX fonts.
--- 
--- Supports mathematical LaTeX accepted by RaTeX in display style.
--- Invalid or unsupported Lua source is reported as a runtime error.
---@class Kinematic.Latex2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Latex2D, callback:fun(object:Kinematic.Latex2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field text Kinematic.Track<string> LaTeX math source, without dollar delimiters. Default: "e^{i\\pi}+1=0".
---@field size Kinematic.Track<number> Font size in logical canvas units. Default: 64. Minimum: 0.
---@field thickness Kinematic.Track<number> Extra glyph thickness in logical canvas units. Default: 0. Minimum: 0.
---@field selection Kinematic.Track<Kinematic.LatexSelection> Mark identifiers that retain full opacity. An empty list restores the whole formula. Default: [].
---@field dim_opacity Kinematic.Track<number> Relative opacity outside the selection. Default: 0.25. Minimum: 0. Maximum: 1.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Latex2D = {}

--- Moves matching glyphs and fades added or removed glyphs.
--- Group matches whole words and individual symbols instead. Default: false.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@param group boolean?
---@return Kinematic.Animation
function Latex2D:morph(text, group) end

--- Crossfades the current formula into the new formula.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@return Kinematic.Animation
function Latex2D:fade(text) end

--- Dims parts outside the chosen `\mark{id}{body}` groups. Pass an identifier or a list of identifiers. Nil or {} restores the full formula.
---@param marks? Kinematic.LatexSelection
---@return Kinematic.Animation
function Latex2D:select(marks) end

--- Initial track values and resources for latex_2d.
---@class Kinematic.Latex2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field text? Kinematic.TrackInput<string> LaTeX math source, without dollar delimiters. Default: "e^{i\\pi}+1=0".
---@field size? Kinematic.TrackInput<number> Font size in logical canvas units. Default: 64. Minimum: 0.
---@field thickness? Kinematic.TrackInput<number> Extra glyph thickness in logical canvas units. Default: 0. Minimum: 0.
---@field selection? Kinematic.TrackInput<Kinematic.LatexSelection> Mark identifiers that retain full opacity. An empty list restores the whole formula. Default: [].
---@field dim_opacity? Kinematic.TrackInput<number> Relative opacity outside the selection. Default: 0.25. Minimum: 0. Maximum: 1.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in LaTeX math scene object, rendered with embedded KaTeX fonts.
--- 
--- Supports mathematical LaTeX accepted by RaTeX in display style.
--- Invalid or unsupported Lua source is reported as a runtime error.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Latex2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Latex2D
function k.latex_2d(options) end

--- Transformable scene object that groups an ordered set of child objects.
---@class Kinematic.Group2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Group2D, callback:fun(object:Kinematic.Group2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Group2D = {}

--- Initial track values and resources for group_2d.
---@class Kinematic.Group2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Transformable scene object that groups an ordered set of child objects.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Group2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Group2D
function k.group_2d(options) end

--- A two-dimensional node that lays out its children procedurally.
---@class Kinematic.Container2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Container2D, callback:fun(object:Kinematic.Container2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field gap Kinematic.Vec2Track Spacing between children on each layout axis in local coordinates. Default: [0, 0].
---@field direction Kinematic.Track<'horizontal'|'horizontal_reverse'|'vertical'|'vertical_reverse'> Axis and direction used to arrange the container children. Default: "horizontal".
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Container2D = {}

--- Initial track values and resources for container_2d.
---@class Kinematic.Container2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field gap? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Spacing between children on each layout axis in local coordinates. Default: [0, 0].
---@field direction? Kinematic.TrackInput<'horizontal'|'horizontal_reverse'|'vertical'|'vertical_reverse'> Axis and direction used to arrange the container children. Default: "horizontal".
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- A two-dimensional node that lays out its children procedurally.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Container2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Container2D
function k.container_2d(options) end

--- Independent 2D Skia viewport with its own camera.
---@class Kinematic.Canvas2D: Kinematic.Object
---@field signal fun(self:Kinematic.Canvas2D, callback:fun(object:Kinematic.Canvas2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field clear Kinematic.ColorTrack Color used to clear the canvas before drawing its children. Default: [0, 0, 0, 0].
---@field filter Kinematic.Track<'nearest'|'linear'> Sampling used by previews and projections of this canvas. Defaults to "nearest". Default: "nearest".
---@field camera_position Kinematic.Vec2Track Position observed at the center of the viewport. Default: [0, 0].
---@field camera_zoom Kinematic.Track<number> Magnification applied to the scene. Default: 1. Minimum: 0.000001.
---@field camera_rotation Kinematic.Track<number> Rotation of the view in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
local Canvas2D = {}

--- Returns the live texture produced by a canvas object.
--- Use it as another object source or shader texture input.
---@return Kinematic.Texture
function Canvas2D:texture() end

--- Returns the axis-aligned scene rectangle visible to this 2D canvas camera, ignoring camera rotation.
---@return Kinematic.Rect2
function Canvas2D:camera_rect() end

--- Initial track values and resources for canvas_2d.
---@class Kinematic.Canvas2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field clear? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color used to clear the canvas before drawing its children. Default: [0, 0, 0, 0].
---@field filter? Kinematic.TrackInput<'nearest'|'linear'> Sampling used by previews and projections of this canvas. Defaults to "nearest". Default: "nearest".
---@field camera_position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position observed at the center of the viewport. Default: [0, 0].
---@field camera_zoom? Kinematic.TrackInput<number> Magnification applied to the scene. Default: 1. Minimum: 0.000001.
---@field camera_rotation? Kinematic.TrackInput<number> Rotation of the view in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.

--- Independent 2D Skia viewport with its own camera.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Canvas2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Canvas2D
function k.canvas_2d(options) end

--- 2D rectangle sampling the premultiplied output of a canvas.
---@class Kinematic.Projection2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Projection2D, callback:fun(object:Kinematic.Projection2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [256, 256].
---@field round Kinematic.QuadTrack Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left. Default: [0, 0, 0, 0].
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [0.0, 0.0, 0.0, 0.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
local Projection2D = {}

--- Initial track values and resources for projection_2d.
---@class Kinematic.Projection2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [256, 256].
---@field round? Kinematic.TrackInput<Kinematic.Quad>|{a?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,c?:Kinematic.TrackInput<number>,d?:Kinematic.TrackInput<number>} Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left. Default: [0, 0, 0, 0].
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [0.0, 0.0, 0.0, 0.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- 2D rectangle sampling the premultiplied output of a canvas.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Projection2DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Projection2D
function k.projection_2d(options) end

--- Sphere centered on its local origin.
---@class Kinematic.Sphere: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Sphere, callback:fun(object:Kinematic.Sphere, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field radius Kinematic.Track<number> Radius in local coordinates. Default: 0.5. Minimum: 0.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Sphere = {}

--- Initial track values and resources for sphere.
---@class Kinematic.SphereOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field radius? Kinematic.TrackInput<number> Radius in local coordinates. Default: 0.5. Minimum: 0.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Sphere centered on its local origin.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.SphereOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Sphere
function k.sphere(options) end

--- Torus centered on its local origin with its ring around the Y axis.
---@class Kinematic.Torus: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Torus, callback:fun(object:Kinematic.Torus, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field major_radius Kinematic.Track<number> Distance from the torus center to the center of its tube in local units. Default: 0.375. Minimum: 0.
---@field minor_radius Kinematic.Track<number> Radius of the torus tube in local units. Default: 0.125. Minimum: 0.
---@field major_segments Kinematic.Track<integer> Number of subdivisions around the torus ring, between 3 and 256. Default: 32. Minimum: 3. Maximum: 256.
---@field minor_segments Kinematic.Track<integer> Number of subdivisions around the torus tube, between 3 and 256. Default: 16. Minimum: 3. Maximum: 256.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Torus = {}

--- Initial track values and resources for torus.
---@class Kinematic.TorusOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field major_radius? Kinematic.TrackInput<number> Distance from the torus center to the center of its tube in local units. Default: 0.375. Minimum: 0.
---@field minor_radius? Kinematic.TrackInput<number> Radius of the torus tube in local units. Default: 0.125. Minimum: 0.
---@field major_segments? Kinematic.TrackInput<integer> Number of subdivisions around the torus ring, between 3 and 256. Default: 32. Minimum: 3. Maximum: 256.
---@field minor_segments? Kinematic.TrackInput<integer> Number of subdivisions around the torus tube, between 3 and 256. Default: 16. Minimum: 3. Maximum: 256.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Torus centered on its local origin with its ring around the Y axis.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.TorusOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Torus
function k.torus(options) end

--- Regular-base prism centered on its local origin.
---@class Kinematic.Prism: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Prism, callback:fun(object:Kinematic.Prism, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec3Track Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides Kinematic.Track<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field top_cap Kinematic.Track<boolean> Closes the top of the prism when true. Default: true.
---@field bottom_cap Kinematic.Track<boolean> Closes the bottom of the prism when true. Default: true.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Prism = {}

--- Initial track values and resources for prism.
---@class Kinematic.PrismOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field top_cap? Kinematic.TrackInput<boolean> Closes the top of the prism when true. Default: true.
---@field bottom_cap? Kinematic.TrackInput<boolean> Closes the bottom of the prism when true. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Regular-base prism centered on its local origin.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PrismOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Prism
function k.prism(options) end

--- Regular-base pyramid centered on its local origin with its apex facing positive Y.
---@class Kinematic.Pyramid: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Pyramid, callback:fun(object:Kinematic.Pyramid, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec3Track Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides Kinematic.Track<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field cap Kinematic.Track<boolean> Closes the base of the pyramid when true. Default: true.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Pyramid = {}

--- Initial track values and resources for pyramid.
---@class Kinematic.PyramidOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field cap? Kinematic.TrackInput<boolean> Closes the base of the pyramid when true. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Regular-base pyramid centered on its local origin with its apex facing positive Y.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PyramidOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Pyramid
function k.pyramid(options) end

--- Plane in local XY with its front facing positive Z.
---@class Kinematic.Plane: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Plane, callback:fun(object:Kinematic.Plane, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [1, 1].
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Plane = {}

--- Initial track values and resources for plane.
---@class Kinematic.PlaneOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Plane in local XY with its front facing positive Z.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PlaneOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Plane
function k.plane(options) end

--- Flat regular polygon with its front facing positive Z.
---@class Kinematic.RegularPolygon3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.RegularPolygon3D, callback:fun(object:Kinematic.RegularPolygon3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [1, 1].
---@field sides Kinematic.Track<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local RegularPolygon3D = {}

--- Initial track values and resources for regular_polygon_3d.
---@class Kinematic.RegularPolygon3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Flat regular polygon with its front facing positive Z.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.RegularPolygon3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.RegularPolygon3D
function k.regular_polygon_3d(options) end

--- Built-in 3D line scene object with independently animatable arrowheads.
---@class Kinematic.Line3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Line3D, callback:fun(object:Kinematic.Line3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field from Kinematic.Vec3Track Starting point in local coordinates. Default: [-0.5, 0, 0].
---@field to Kinematic.Vec3Track Ending point in local coordinates. Default: [0.5, 0, 0].
---@field thickness Kinematic.Track<number> Diameter of the line body. Default: 0.05. Minimum: 0.
---@field from_arrow_size Kinematic.Track<number> Length of the arrowhead at the starting point. Default: 0. Minimum: 0.
---@field to_arrow_size Kinematic.Track<number> Length of the arrowhead at the ending point. Default: 0. Minimum: 0.
---@field line_sides Kinematic.Track<integer> Number of sides around the line body. Default: 32. Minimum: 3. Maximum: 256.
---@field arrow_sides Kinematic.Track<integer> Number of sides around each arrowhead. Default: 32. Minimum: 3. Maximum: 256.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Line3D = {}

--- Initial track values and resources for line_3d.
---@class Kinematic.Line3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field from? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Starting point in local coordinates. Default: [-0.5, 0, 0].
---@field to? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Ending point in local coordinates. Default: [0.5, 0, 0].
---@field thickness? Kinematic.TrackInput<number> Diameter of the line body. Default: 0.05. Minimum: 0.
---@field from_arrow_size? Kinematic.TrackInput<number> Length of the arrowhead at the starting point. Default: 0. Minimum: 0.
---@field to_arrow_size? Kinematic.TrackInput<number> Length of the arrowhead at the ending point. Default: 0. Minimum: 0.
---@field line_sides? Kinematic.TrackInput<integer> Number of sides around the line body. Default: 32. Minimum: 3. Maximum: 256.
---@field arrow_sides? Kinematic.TrackInput<integer> Number of sides around each arrowhead. Default: 32. Minimum: 3. Maximum: 256.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Built-in 3D line scene object with independently animatable arrowheads.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Line3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Line3D
function k.line_3d(options) end

--- Textured plane in local XY with its front facing positive Z.
---@class Kinematic.Image3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Image3D, callback:fun(object:Kinematic.Image3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [1, 1].
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: true.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Image3D = {}

--- Samples a 2D or 3D image object at a local vec2 position and returns its color.
--- Requires an image source on the object.
---@param position Kinematic.Vec2
---@return Kinematic.Color
function Image3D:get_pixel_color(position) end

--- Initial track values and resources for image_3d.
---@class Kinematic.Image3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: true.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Textured plane in local XY with its front facing positive Z.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Image3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Image3D
function k.image_3d(options) end

--- Built-in extruded text scene object.
---@class Kinematic.Text3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Text3D, callback:fun(object:Kinematic.Text3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field text Kinematic.Track<string> Text displayed by the object. Default: "Text!".
---@field size Kinematic.Track<number> Font size in world units. Default: 1. Minimum: 0.
---@field align Kinematic.Track<number> Horizontal line alignment from `-1` left to `1` right. Default: 0. Minimum: -1. Maximum: 1.
---@field thickness Kinematic.Track<number> Extra glyph thickness in world units. Default: 0. Minimum: 0.
---@field depth Kinematic.Track<number> Extrusion depth in world units. Default: 0.1. Minimum: 0.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Text3D = {}

--- Moves matching glyphs and fades added or removed glyphs.
--- Group matches whole words and individual symbols instead. Default: false.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@param group boolean?
---@return Kinematic.Animation
function Text3D:morph(text, group) end

--- Initial track values and resources for text_3d.
---@class Kinematic.Text3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field text? Kinematic.TrackInput<string> Text displayed by the object. Default: "Text!".
---@field size? Kinematic.TrackInput<number> Font size in world units. Default: 1. Minimum: 0.
---@field align? Kinematic.TrackInput<number> Horizontal line alignment from `-1` left to `1` right. Default: 0. Minimum: -1. Maximum: 1.
---@field thickness? Kinematic.TrackInput<number> Extra glyph thickness in world units. Default: 0. Minimum: 0.
---@field depth? Kinematic.TrackInput<number> Extrusion depth in world units. Default: 0.1. Minimum: 0.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Built-in extruded text scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Text3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Text3D
function k.text_3d(options) end

--- Built-in extruded LaTeX math scene object.
--- 
--- Supports mathematical LaTeX accepted by RaTeX in display style.
--- Invalid or unsupported Lua source is reported as a runtime error.
---@class Kinematic.Latex3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Latex3D, callback:fun(object:Kinematic.Latex3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field text Kinematic.Track<string> LaTeX math source, without dollar delimiters. Default: "e^{i\\pi}+1=0".
---@field size Kinematic.Track<number> Formula size in world units. Default: 1. Minimum: 0.
---@field thickness Kinematic.Track<number> Extra glyph thickness in world units. Default: 0. Minimum: 0.
---@field depth Kinematic.Track<number> Extrusion depth in world units. Default: 0.1. Minimum: 0.
---@field selection Kinematic.Track<Kinematic.LatexSelection> Mark identifiers that retain full opacity. An empty list restores the whole formula. Default: [].
---@field dim_opacity Kinematic.Track<number> Relative opacity outside the selection. Default: 0.25. Minimum: 0. Maximum: 1.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Latex3D = {}

--- Moves matching glyphs and fades added or removed glyphs.
--- Group matches whole words and individual symbols instead. Default: false.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@param group boolean?
---@return Kinematic.Animation
function Latex3D:morph(text, group) end

--- Crossfades the current formula into the new formula.
--- Returns an animation; call `:play(duration, easing)` to schedule it.
---@param text string
---@return Kinematic.Animation
function Latex3D:fade(text) end

--- Dims parts outside the chosen `\mark{id}{body}` groups. Pass an identifier or a list of identifiers. Nil or {} restores the full formula.
---@param marks? Kinematic.LatexSelection
---@return Kinematic.Animation
function Latex3D:select(marks) end

--- Initial track values and resources for latex_3d.
---@class Kinematic.Latex3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field text? Kinematic.TrackInput<string> LaTeX math source, without dollar delimiters. Default: "e^{i\\pi}+1=0".
---@field size? Kinematic.TrackInput<number> Formula size in world units. Default: 1. Minimum: 0.
---@field thickness? Kinematic.TrackInput<number> Extra glyph thickness in world units. Default: 0. Minimum: 0.
---@field depth? Kinematic.TrackInput<number> Extrusion depth in world units. Default: 0.1. Minimum: 0.
---@field selection? Kinematic.TrackInput<Kinematic.LatexSelection> Mark identifiers that retain full opacity. An empty list restores the whole formula. Default: [].
---@field dim_opacity? Kinematic.TrackInput<number> Relative opacity outside the selection. Default: 0.25. Minimum: 0. Maximum: 1.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Built-in extruded LaTeX math scene object.
--- 
--- Supports mathematical LaTeX accepted by RaTeX in display style.
--- Invalid or unsupported Lua source is reported as a runtime error.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Latex3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Latex3D
function k.latex_3d(options) end

--- Container inheriting three-dimensional transforms.
---@class Kinematic.Group3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Group3D, callback:fun(object:Kinematic.Group3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Group3D = {}

--- Initial track values and resources for group_3d.
---@class Kinematic.Group3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Container inheriting three-dimensional transforms.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Group3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Group3D
function k.group_3d(options) end

--- A three-dimensional node that lays out its children procedurally.
---@class Kinematic.Container3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Container3D, callback:fun(object:Kinematic.Container3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field gap Kinematic.Vec3Track Spacing between children on each layout axis in local coordinates. Default: [0, 0, 0].
---@field direction Kinematic.Track<'horizontal'|'horizontal_reverse'|'vertical'|'vertical_reverse'|'depth'|'depth_reverse'> Axis and direction used to arrange the container children. Default: "horizontal".
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Container3D = {}

--- Initial track values and resources for container_3d.
---@class Kinematic.Container3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field gap? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Spacing between children on each layout axis in local coordinates. Default: [0, 0, 0].
---@field direction? Kinematic.TrackInput<'horizontal'|'horizontal_reverse'|'vertical'|'vertical_reverse'|'depth'|'depth_reverse'> Axis and direction used to arrange the container children. Default: "horizontal".
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- A three-dimensional node that lays out its children procedurally.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Container3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Container3D
function k.container_3d(options) end

--- Independent 3D perspective viewport with its own camera.
---@class Kinematic.Canvas3D: Kinematic.Object
---@field signal fun(self:Kinematic.Canvas3D, callback:fun(object:Kinematic.Canvas3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field clear Kinematic.ColorTrack Color used to clear the canvas before drawing its children. Default: [0, 0, 0, 0].
---@field filter Kinematic.Track<'nearest'|'linear'> Sampling used by previews and projections of this canvas. Defaults to "nearest". Default: "nearest".
---@field camera_mode Kinematic.Track<'perspective'|'orthogonal'> Projection mode. Default: "perspective".
---@field camera_position Kinematic.Vec3Track Position in canvas coordinates. Defaults to `(0, 0, 3)`. Default: [0, 0, 3].
---@field camera_rotation Kinematic.QuaternionTrack Orientation looking along local negative Z, with positive Y up. Default: [0.0, 0.0, 0.0, 1.0].
---@field camera_fov Kinematic.Track<number> Vertical field of view in radians, or view height in orthogonal mode. Default: 0.7853982. Minimum: 0.000001.
---@field camera_near Kinematic.Track<number> Near clipping plane distance. Default: 0.1. Minimum: 0.000001.
---@field camera_far Kinematic.Track<number> Far clipping plane distance. Default: 1000. Minimum: 0.000001.
---@field ambient_color Kinematic.ColorTrack Ambient light color. Alpha does not affect lighting. Default: [1, 1, 1, 1].
---@field ambient_intensity Kinematic.Track<number> Nonnegative ambient light intensity multiplier. Default: 0.4. Minimum: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Canvas3D = {}

--- Creates an animation moving a 3D canvas camera to position and aiming at target.
--- Both values must be vec3. Call :play to schedule it.
---@param options {position:Kinematic.Value,target:Kinematic.Value}
---@return Kinematic.Animation
function Canvas3D:focus_camera(options) end

--- Returns the live texture produced by a canvas object.
--- Use it as another object source or shader texture input.
---@return Kinematic.Texture
function Canvas3D:texture() end

--- Initial track values and resources for canvas_3d.
---@class Kinematic.Canvas3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field clear? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color used to clear the canvas before drawing its children. Default: [0, 0, 0, 0].
---@field filter? Kinematic.TrackInput<'nearest'|'linear'> Sampling used by previews and projections of this canvas. Defaults to "nearest". Default: "nearest".
---@field camera_mode? Kinematic.TrackInput<'perspective'|'orthogonal'> Projection mode. Default: "perspective".
---@field camera_position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position in canvas coordinates. Defaults to `(0, 0, 3)`. Default: [0, 0, 3].
---@field camera_rotation? Kinematic.TrackInput<Kinematic.Quaternion> Orientation looking along local negative Z, with positive Y up. Default: [0.0, 0.0, 0.0, 1.0].
---@field camera_fov? Kinematic.TrackInput<number> Vertical field of view in radians, or view height in orthogonal mode. Default: 0.7853982. Minimum: 0.000001.
---@field camera_near? Kinematic.TrackInput<number> Near clipping plane distance. Default: 0.1. Minimum: 0.000001.
---@field camera_far? Kinematic.TrackInput<number> Far clipping plane distance. Default: 1000. Minimum: 0.000001.
---@field ambient_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Ambient light color. Alpha does not affect lighting. Default: [1, 1, 1, 1].
---@field ambient_intensity? Kinematic.TrackInput<number> Nonnegative ambient light intensity multiplier. Default: 0.4. Minimum: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Independent 3D perspective viewport with its own camera.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Canvas3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Canvas3D
function k.canvas_3d(options) end

--- Unlit 3D plane sampling the premultiplied output of a canvas.
---@class Kinematic.Projection3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Projection3D, callback:fun(object:Kinematic.Projection3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field size Kinematic.Vec2Track Geometry dimensions in local coordinates. Default: [1, 1].
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local Projection3D = {}

--- Initial track values and resources for projection_3d.
---@class Kinematic.Projection3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Unlit 3D plane sampling the premultiplied output of a canvas.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.Projection3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.Projection3D
function k.projection_3d(options) end

--- Light shining along its local negative Z axis.
---@class Kinematic.DirectionalLight3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.DirectionalLight3D, callback:fun(object:Kinematic.DirectionalLight3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field color Kinematic.ColorTrack Color emitted by the light. Default: [1, 1, 1, 1].
---@field intensity Kinematic.Track<number> Nonnegative light intensity multiplier. Default: 1. Minimum: 0.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local DirectionalLight3D = {}

--- Initial track values and resources for directional_light.
---@class Kinematic.DirectionalLight3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color emitted by the light. Default: [1, 1, 1, 1].
---@field intensity? Kinematic.TrackInput<number> Nonnegative light intensity multiplier. Default: 1. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Light shining along its local negative Z axis.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.DirectionalLight3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.DirectionalLight3D
function k.directional_light(options) end

--- Light shining in every direction from its position.
---@class Kinematic.PointLight3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.PointLight3D, callback:fun(object:Kinematic.PointLight3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field color Kinematic.ColorTrack Color emitted by the light. Default: [1, 1, 1, 1].
---@field intensity Kinematic.Track<number> Nonnegative light intensity multiplier. Default: 1. Minimum: 0.
---@field constant Kinematic.Track<number> Constant term of light falloff: 1 / (constant + linear * distance + quadratic * distance squared). Default: 1. Minimum: 0.
---@field linear Kinematic.Track<number> Linear coefficient of light falloff with distance. Default: 0. Minimum: 0.
---@field quadratic Kinematic.Track<number> Quadratic coefficient of light falloff with distance squared. Default: 0. Minimum: 0.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local PointLight3D = {}

--- Initial track values and resources for point_light.
---@class Kinematic.PointLight3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color emitted by the light. Default: [1, 1, 1, 1].
---@field intensity? Kinematic.TrackInput<number> Nonnegative light intensity multiplier. Default: 1. Minimum: 0.
---@field constant? Kinematic.TrackInput<number> Constant term of light falloff: 1 / (constant + linear * distance + quadratic * distance squared). Default: 1. Minimum: 0.
---@field linear? Kinematic.TrackInput<number> Linear coefficient of light falloff with distance. Default: 0. Minimum: 0.
---@field quadratic? Kinematic.TrackInput<number> Quadratic coefficient of light falloff with distance squared. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Light shining in every direction from its position.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PointLight3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.PointLight3D
function k.point_light(options) end

--- Light shining in a cone along its local negative Z axis.
---@class Kinematic.SpotLight3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.SpotLight3D, callback:fun(object:Kinematic.SpotLight3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field color Kinematic.ColorTrack Color emitted by the light. Default: [1, 1, 1, 1].
---@field intensity Kinematic.Track<number> Nonnegative light intensity multiplier. Default: 1. Minimum: 0.
---@field constant Kinematic.Track<number> Constant term of light falloff: 1 / (constant + linear * distance + quadratic * distance squared). Default: 1. Minimum: 0.
---@field linear Kinematic.Track<number> Linear coefficient of light falloff with distance. Default: 0. Minimum: 0.
---@field quadratic Kinematic.Track<number> Quadratic coefficient of light falloff with distance squared. Default: 0. Minimum: 0.
---@field cutoff Kinematic.Track<number> Spotlight cone cutoff angle in radians. Default: 0.7853982. Minimum: 0.001. Maximum: 3.14159.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
local SpotLight3D = {}

--- Initial track values and resources for spot_light.
---@class Kinematic.SpotLight3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color emitted by the light. Default: [1, 1, 1, 1].
---@field intensity? Kinematic.TrackInput<number> Nonnegative light intensity multiplier. Default: 1. Minimum: 0.
---@field constant? Kinematic.TrackInput<number> Constant term of light falloff: 1 / (constant + linear * distance + quadratic * distance squared). Default: 1. Minimum: 0.
---@field linear? Kinematic.TrackInput<number> Linear coefficient of light falloff with distance. Default: 0. Minimum: 0.
---@field quadratic? Kinematic.TrackInput<number> Quadratic coefficient of light falloff with distance squared. Default: 0. Minimum: 0.
---@field cutoff? Kinematic.TrackInput<number> Spotlight cone cutoff angle in radians. Default: 0.7853982. Minimum: 0.001. Maximum: 3.14159.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Light shining in a cone along its local negative Z axis.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.SpotLight3DOptions Track initializers, name, identifier, and resources.
---@return Kinematic.SpotLight3D
function k.spot_light(options) end

--- Initial track values and resources for square.
---@class Kinematic.RegularPolygon2DOptions_square: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [256, 256].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].

--- Built-in regular polygon scene object.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.RegularPolygon2DOptions_square Track initializers, name, identifier, and resources.
---@return Kinematic.RegularPolygon2D
function k.square(options) end

--- Initial track values and resources for triangle_3d.
---@class Kinematic.RegularPolygon3DOptions_triangle_3d: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 3. Minimum: 3. Maximum: 256.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Flat regular polygon with its front facing positive Z.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.RegularPolygon3DOptions_triangle_3d Track initializers, name, identifier, and resources.
---@return Kinematic.RegularPolygon3D
function k.triangle_3d(options) end

--- Initial track values and resources for square_3d.
---@class Kinematic.RegularPolygon3DOptions_square_3d: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Flat regular polygon with its front facing positive Z.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.RegularPolygon3DOptions_square_3d Track initializers, name, identifier, and resources.
---@return Kinematic.RegularPolygon3D
function k.square_3d(options) end

--- Initial track values and resources for circle_3d.
---@class Kinematic.RegularPolygon3DOptions_circle_3d: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 32. Minimum: 3. Maximum: 256.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Flat regular polygon with its front facing positive Z.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.RegularPolygon3DOptions_circle_3d Track initializers, name, identifier, and resources.
---@return Kinematic.RegularPolygon3D
function k.circle_3d(options) end

--- Initial track values and resources for tetrahedron.
---@class Kinematic.PrismOptions_tetrahedron: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 3. Minimum: 3. Maximum: 256.
---@field top_cap? Kinematic.TrackInput<boolean> Closes the top of the prism when true. Default: true.
---@field bottom_cap? Kinematic.TrackInput<boolean> Closes the bottom of the prism when true. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Regular-base prism centered on its local origin.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PrismOptions_tetrahedron Track initializers, name, identifier, and resources.
---@return Kinematic.Prism
function k.tetrahedron(options) end

--- Initial track values and resources for cube.
---@class Kinematic.PrismOptions_cube: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 4. Minimum: 3. Maximum: 256.
---@field top_cap? Kinematic.TrackInput<boolean> Closes the top of the prism when true. Default: true.
---@field bottom_cap? Kinematic.TrackInput<boolean> Closes the bottom of the prism when true. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Regular-base prism centered on its local origin.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PrismOptions_cube Track initializers, name, identifier, and resources.
---@return Kinematic.Prism
function k.cube(options) end

--- Initial track values and resources for cylinder.
---@class Kinematic.PrismOptions_cylinder: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 32. Minimum: 3. Maximum: 256.
---@field top_cap? Kinematic.TrackInput<boolean> Closes the top of the prism when true. Default: true.
---@field bottom_cap? Kinematic.TrackInput<boolean> Closes the bottom of the prism when true. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Regular-base prism centered on its local origin.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PrismOptions_cylinder Track initializers, name, identifier, and resources.
---@return Kinematic.Prism
function k.cylinder(options) end

--- Initial track values and resources for cone.
---@class Kinematic.PyramidOptions_cone: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field size? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Geometry dimensions in local coordinates. Default: [1, 1, 1].
---@field sides? Kinematic.TrackInput<integer> Number of sides of the regular polygon, between 3 and 256. Default: 32. Minimum: 3. Maximum: 256.
---@field cap? Kinematic.TrackInput<boolean> Closes the base of the pyramid when true. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.

--- Regular-base pyramid centered on its local origin with its apex facing positive Y.
--- Creates an object in this scene; attach it to a group or canvas to activate it.
---@param options? Kinematic.PyramidOptions_cone Track initializers, name, identifier, and resources.
---@return Kinematic.Pyramid
function k.cone(options) end

--- Scripted 2D object with local drawing, tracked properties, and fixed-step simulation.
---@class Kinematic.Script2D: Kinematic.Spatial2D
---@field signal fun(self:Kinematic.Script2D, callback:fun(object:Kinematic.Script2D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field position Kinematic.Vec2Track Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2Track Scale of the entity on each axis. Default: [1, 1].
---@field rotation Kinematic.Track<number> Rotation of the entity in radians. Default: 0.
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity Kinematic.Track<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index Kinematic.Track<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera Kinematic.Track<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field fill Kinematic.PaintTrack Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.PaintTrack Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width Kinematic.Track<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field blur Kinematic.Track<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2Track Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur Kinematic.Track<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread Kinematic.Track<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.ColorTrack Shadow color. Default: [0, 0, 0, 0].
---@field auto_update Kinematic.Track<boolean> Whether [`SimulationState::on_update`] runs automatically on project frames. Drawing is unaffected, so a paused simulation keeps showing its latest state. During seek replay, the value is sampled from its historical track at every frame. Default: true.
local Script2D = {}

--- Sets simulation dependencies from own property names, property handles, or other simulation objects.
--- Dependencies are sampled at each fixed step. Cyclic dependencies are rejected.
---@param inputs table<string,Kinematic.Track|Kinematic.Object|Kinematic.Audio|string>
function Script2D:inputs(inputs) end

--- Returns an independent copy of the simulation state for inspection.
---@return table
function Script2D:state() end

--- Schedules one explicit simulation update at the current time.
--- Use auto_update to control automatic fixed-step updates.
function Script2D:update() end

--- Schedules a simulation checkpoint at the current time for later seek replay.
function Script2D:checkpoint() end

--- Schedules a callback that changes simulation state at the current time.
--- Mutable data must live in state; callbacks cannot capture mutable external upvalues.
---@param callback fun(state:table)
function Script2D:mutate(callback) end

--- Evaluated track values available to scripted callbacks.
---@class Kinematic.Script2DView
---@field state table Simulation state; read-only during drawing and bounds.
---@field uniforms table<string,number|Kinematic.Value> Evaluated shader uniforms.
---@field position Kinematic.Vec2 Position of the entity. Default: [0, 0].
---@field origin Kinematic.Vec2 Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale Kinematic.Vec2 Scale of the entity on each axis. Default: [1, 1].
---@field rotation number Rotation of the entity in radians. Default: 0.
---@field visibility boolean Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity number Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index integer Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera boolean Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field fill Kinematic.Paint Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke Kinematic.Paint Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width number Width used to outline the style. Default: 0. Minimum: 0.
---@field blur number Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset Kinematic.Vec2 Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur number Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread number Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color Kinematic.Color Shadow color. Default: [0, 0, 0, 0].
---@field auto_update boolean Whether [`SimulationState::on_update`] runs automatically on project frames. Drawing is unaffected, so a paused simulation keeps showing its latest state. During seek replay, the value is sampled from its historical track at every frame. Default: true.

--- Initial track values and resources for script_2d.
---@class Kinematic.Script2DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field position? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Position of the entity. Default: [0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Scale of the entity on each axis. Default: [1, 1].
---@field rotation? Kinematic.TrackInput<number> Rotation of the entity in radians. Default: 0.
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field opacity? Kinematic.TrackInput<number> Transparency applied while drawing this entity, from `0` to `1`. Default: 1. Minimum: 0. Maximum: 1.
---@field z_index? Kinematic.TrackInput<integer> Stacking order among sibling objects. Higher values are drawn in front. Default: 0.
---@field follows_camera? Kinematic.TrackInput<boolean> Whether this entity and its subtree are affected by the canvas camera. Default: true.
---@field fill? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to fill the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke? Kinematic.TrackInput<Kinematic.Paint>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Paint used to outline the style. Default: [1.0, 1.0, 1.0, 1.0].
---@field stroke_width? Kinematic.TrackInput<number> Width used to outline the style. Default: 0. Minimum: 0.
---@field blur? Kinematic.TrackInput<number> Gaussian blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_offset? Kinematic.TrackInput<Kinematic.Vec2>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>} Shadow offset in local canvas units. Default: [0, 0].
---@field shadow_blur? Kinematic.TrackInput<number> Shadow blur sigma in local canvas units. Default: 0. Minimum: 0.
---@field shadow_spread? Kinematic.TrackInput<number> Distance to expand the shadow silhouette before blurring, in local canvas units. Default: 0. Minimum: 0.
---@field shadow_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Shadow color. Default: [0, 0, 0, 0].
---@field auto_update? Kinematic.TrackInput<boolean> Whether [`SimulationState::on_update`] runs automatically on project frames. Drawing is unaffected, so a paused simulation keeps showing its latest state. During seek replay, the value is sampled from its historical track at every frame. Default: true.

--- Scripted 3D object with mesh drawing, tracked properties, and fixed-step simulation.
---@class Kinematic.Script3D: Kinematic.Spatial3D
---@field signal fun(self:Kinematic.Script3D, callback:fun(object:Kinematic.Script3D, frame:Kinematic.Frame)):Kinematic.Signal Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.
---@field position Kinematic.Vec3Track Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3Track Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.QuaternionTrack Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3Track Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility Kinematic.Track<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field unlit Kinematic.Track<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.ColorTrack Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic Kinematic.Track<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness Kinematic.Track<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.ColorTrack Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width Kinematic.Track<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity Kinematic.Track<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field auto_update Kinematic.Track<boolean> Whether [`SimulationState::on_update`] runs automatically on project frames. Drawing is unaffected, so a paused simulation keeps showing its latest state. During seek replay, the value is sampled from its historical track at every frame. Default: true.
local Script3D = {}

--- Sets simulation dependencies from own property names, property handles, or other simulation objects.
--- Dependencies are sampled at each fixed step. Cyclic dependencies are rejected.
---@param inputs table<string,Kinematic.Track|Kinematic.Object|Kinematic.Audio|string>
function Script3D:inputs(inputs) end

--- Returns an independent copy of the simulation state for inspection.
---@return table
function Script3D:state() end

--- Schedules one explicit simulation update at the current time.
--- Use auto_update to control automatic fixed-step updates.
function Script3D:update() end

--- Schedules a simulation checkpoint at the current time for later seek replay.
function Script3D:checkpoint() end

--- Schedules a callback that changes simulation state at the current time.
--- Mutable data must live in state; callbacks cannot capture mutable external upvalues.
---@param callback fun(state:table)
function Script3D:mutate(callback) end

--- Evaluated track values available to scripted callbacks.
---@class Kinematic.Script3DView
---@field state table Simulation state; read-only during drawing and bounds.
---@field uniforms table<string,number|Kinematic.Value> Evaluated shader uniforms.
---@field position Kinematic.Vec3 Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin Kinematic.Vec3 Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation Kinematic.Quaternion Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale Kinematic.Vec3 Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility boolean Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field unlit boolean Draws the surface without lighting when true. Default: false.
---@field albedo Kinematic.Color Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic number Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness number Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color Kinematic.Color Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width number Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity number Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field auto_update boolean Whether [`SimulationState::on_update`] runs automatically on project frames. Drawing is unaffected, so a paused simulation keeps showing its latest state. During seek replay, the value is sampled from its historical track at every frame. Default: true.

--- Initial track values and resources for script_3d.
---@class Kinematic.Script3DOptions: Kinematic.ResourceOptions
---@field id? string Stable identifier used to preserve object identity across reloads.
---@field name? string Display name in the scene tree.
---@field position? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Position relative to the parent in local coordinates. Default: [0, 0, 0].
---@field origin? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Pivot relative to half the entity size. Values are not clamped. Default: [0, 0, 0].
---@field rotation? Kinematic.TrackInput<Kinematic.Quaternion> Local orientation as a quaternion. Use k.axis_angle to construct a rotation. Default: [0.0, 0.0, 0.0, 1.0].
---@field scale? Kinematic.TrackInput<Kinematic.Vec3>|{x?:Kinematic.TrackInput<number>,y?:Kinematic.TrackInput<number>,z?:Kinematic.TrackInput<number>} Local scale multiplier on each axis. Default: [1, 1, 1].
---@field visibility? Kinematic.TrackInput<boolean> Whether this entity and, for containers, its subtree are drawn. Default: true.
---@field unlit? Kinematic.TrackInput<boolean> Draws the surface without lighting when true. Default: false.
---@field albedo? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Base surface color used by lighting. Default: [1, 1, 1, 1].
---@field metallic? Kinematic.TrackInput<number> Metallic fraction, from zero for a dielectric to one for a metal. Default: 0. Minimum: 0. Maximum: 1.
---@field roughness? Kinematic.TrackInput<number> Surface roughness, from 0.04 for a smooth surface to one for a rough surface. Default: 0.7. Minimum: 0.04. Maximum: 1.
---@field outline_color? Kinematic.TrackInput<Kinematic.Color>|{r?:Kinematic.TrackInput<number>,g?:Kinematic.TrackInput<number>,b?:Kinematic.TrackInput<number>,a?:Kinematic.TrackInput<number>} Color of the mesh outline. Default: [1, 1, 1, 1].
---@field outline_width? Kinematic.TrackInput<number> Width of the mesh outline in screen pixels. Default: 0. Minimum: 0.
---@field opacity? Kinematic.TrackInput<number> Surface opacity, from zero for transparent to one for opaque. Default: 1. Minimum: 0. Maximum: 1.
---@field auto_update? Kinematic.TrackInput<boolean> Whether [`SimulationState::on_update`] runs automatically on project frames. Drawing is unaffected, so a paused simulation keeps showing its latest state. During seek replay, the value is sampled from its historical track at every frame. Default: true.

return k
