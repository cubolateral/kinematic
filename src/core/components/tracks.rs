use crate::core::{
    TrackAddress, TrackCurve, TrackExpression, TrackOverride, TrackStorage, TrackValue,
    components::Name,
};
use std::{cell::RefCell, collections::HashMap};

/// The history of one scene track, with independent curves for its writable channels.
#[derive(Clone, Debug)]
pub(crate) struct Track {
    pub(crate) storage: TrackStorage,
    pub(crate) base: TrackValue,
    pub(crate) curves: Vec<(u8, TrackCurve)>,
}

impl Track {
    pub(crate) fn curve(&self, channel: u8) -> Option<&TrackCurve> {
        self.curves
            .iter()
            .find(|(index, _)| *index == channel)
            .map(|(_, curve)| curve)
    }

    pub(crate) fn curve_mut(&mut self, channel: u8) -> &mut TrackCurve {
        let index = self
            .curves
            .iter()
            .position(|(index, _)| *index == channel)
            .unwrap_or_else(|| {
                self.curves
                    .push((channel, TrackCurve::new_curve(*self.storage.limits())));
                self.curves.len() - 1
            });

        &mut self.curves[index].1
    }

    pub(crate) fn has_bindings(&self) -> bool {
        self.curves.iter().any(|(_, curve)| curve.has_bindings())
    }
}

#[derive(Clone, Default)]
pub(crate) struct Tracks {
    pub(crate) tracks: Vec<Track>,
}

impl Tracks {
    pub(crate) fn find(&self, storage: &TrackStorage) -> Option<&Track> {
        self.tracks.iter().find(|track| track.storage.same(storage))
    }

    pub(crate) fn get_or_insert(&mut self, storage: TrackStorage, base: TrackValue) -> &mut Track {
        let index = self
            .tracks
            .iter()
            .position(|track| track.storage.same(&storage))
            .unwrap_or_else(|| {
                self.tracks.push(Track {
                    storage,
                    base,
                    curves: Vec::new(),
                });
                self.tracks.len() - 1
            });

        &mut self.tracks[index]
    }
}

pub(crate) type TrackRead<'a> =
    dyn Fn(&TrackAddress, Option<u8>) -> Result<TrackValue, String> + 'a;

pub(crate) type TrackHistories = RefCell<HashMap<hecs::Entity, Tracks>>;
pub(crate) type BeforeTrackRead<'a> = dyn Fn(&TrackAddress, Option<u8>) -> Result<(), String> + 'a;

pub(crate) struct TrackSampler<'a> {
    pub(crate) world: &'a hecs::World,
    pub(crate) pending: Option<&'a TrackHistories>,
    pub(crate) before_read: Option<&'a BeforeTrackRead<'a>>,
    runtime: Option<&'a dyn crate::core::SceneRuntime>,
    pub(crate) overrides: &'a [TrackOverride],
    stack: RefCell<Vec<(TrackAddress, u8)>>,
    evaluated: RefCell<HashMap<(TrackExpression, u32), TrackValue>>,
}

impl<'a> TrackSampler<'a> {
    pub(crate) fn new(
        world: &'a hecs::World,
        runtime: Option<&'a dyn crate::core::SceneRuntime>,
    ) -> Self {
        Self {
            world,
            pending: None,
            before_read: None,
            runtime,
            overrides: &[],
            stack: RefCell::default(),
            evaluated: RefCell::default(),
        }
    }

    pub(crate) fn sample(
        &self,
        address: &TrackAddress,
        channel: Option<u8>,
        time: f32,
    ) -> Result<TrackValue, String> {
        let mut value = address.storage.get(self.world, address.entity);
        let mut overridden = 0;
        for write in self
            .overrides
            .iter()
            .filter(|write| write.address == *address)
        {
            value = value.with_channels(&write.value, write.mask);
            overridden |= write.mask;
        }

        let mut world_channels = 0;
        let mut samples = [const { None }; 5];
        self.with_track(address, |track| {
            for (index, curve) in &track.curves {
                if overridden & (1 << index) != 0
                    || channel.is_some_and(|channel| channel != *index)
                {
                    continue;
                }

                samples[*index as usize] = if let Some(expression) = curve.binding(time) {
                    Some(Err(expression))
                } else {
                    curve.sample_position(time).map(|(value, world)| {
                        if world {
                            world_channels |= 1 << index;
                        }
                        Ok(value)
                    })
                };
            }
        });

        for (index, sample) in samples.into_iter().enumerate() {
            if let Some(sample) = sample {
                let next = match sample {
                    Ok(value) => value,
                    Err(expression) => self.evaluate(address, index as u8, time, expression)?,
                };
                let next = if world_channels & (1 << index) != 0
                    && let TrackValue::Vector2(point) = next
                {
                    let field = crate::core::components::Transform2D::position_property();
                    if address
                        .storage
                        .same(&TrackStorage::native(field.type_id(), field.info()))
                    {
                        TrackValue::Vector2(self.local_position(address.entity, point, time)?)
                    } else {
                        next
                    }
                } else {
                    next
                };
                value = value.with_channel(&next, index as u8);
            }
        }
        Ok(value)
    }

    fn transform_field<T: crate::core::TrackValueType>(
        &self,
        entity: hecs::Entity,
        field: crate::core::TrackField<T>,
        time: f32,
    ) -> Result<T, String> {
        let address = TrackAddress {
            entity,
            storage: TrackStorage::native(field.type_id(), field.info()),
        };
        if let Some(before) = self.before_read {
            before(&address, None)?;
        }
        Ok(T::from_track_value(self.sample(&address, None, time)?).unwrap())
    }

    fn local_position(
        &self,
        entity: hecs::Entity,
        point: glam::Vec2,
        time: f32,
    ) -> Result<glam::Vec2, String> {
        use crate::core::{
            components::{Transform2D, TreeNode},
            objects::{GlobalTransform, layout_offset_2d, object_box},
        };
        let mut chain = vec![entity];
        while let Some(parent) = self
            .world
            .get::<&TreeNode>(*chain.last().unwrap())
            .ok()
            .and_then(|n| n.parent)
        {
            chain.push(parent);
        }
        let mut parent = GlobalTransform::default();
        for node in chain.into_iter().rev() {
            if !self.world.satisfies::<&Transform2D>(node) {
                continue;
            }
            let rotation = self.transform_field(node, Transform2D::rotation_property(), time)?;
            let scale = self.transform_field(node, Transform2D::scale_property(), time)?;
            let pivot = self.transform_field(node, Transform2D::origin_property(), time)?;
            let mut offset = layout_offset_2d(self.world, node);
            if pivot != glam::Vec2::ZERO {
                offset -= glam::Mat2::from_angle(rotation)
                    * (object_box(self.world, node) * pivot * 0.5 * scale);
            }
            if node == entity {
                let delta = glam::Mat2::from_angle(-parent.rotation) * (point - parent.position);
                let inverse = parent.scale.map(|v| if v == 0.0 { 0.0 } else { v.recip() });
                return Ok(delta * inverse - offset);
            }
            let position = self.transform_field(node, Transform2D::position_property(), time)?;
            parent = parent.append(GlobalTransform {
                position: position + offset,
                rotation,
                scale,
            });
        }
        Ok(point)
    }

    fn with_track(&self, address: &TrackAddress, read: impl FnOnce(&Track)) {
        if let Some(pending) = self.pending {
            let pending = pending.borrow();
            if let Some(track) = pending
                .get(&address.entity)
                .and_then(|tracks| tracks.find(&address.storage))
            {
                read(track);
                return;
            }
        }
        if let Ok(tracks) = self.world.get::<&Tracks>(address.entity)
            && let Some(track) = tracks.find(&address.storage)
        {
            read(track);
        }
    }

    pub(crate) fn initial(
        &self,
        address: &TrackAddress,
        mut value: TrackValue,
    ) -> Result<TrackValue, String> {
        let mut bindings = [None; 5];
        self.with_track(address, |track| {
            for (channel, curve) in &track.curves {
                bindings[*channel as usize] = curve.initial_binding;
            }
        });

        for (channel, binding) in bindings.into_iter().enumerate() {
            if let Some((time, expression)) = binding {
                let sample = self.evaluate(address, channel as u8, time, expression)?;
                value = value.with_channel(&sample, channel as u8);
            }
        }
        Ok(value)
    }

    fn evaluate(
        &self,
        address: &TrackAddress,
        channel: u8,
        time: f32,
        expression: TrackExpression,
    ) -> Result<TrackValue, String> {
        let key = (expression, time.to_bits());
        if let Some(value) = self.evaluated.borrow().get(&key) {
            return Ok(value.clone());
        }

        let current = (address.clone(), channel);
        {
            let mut stack = self.stack.borrow_mut();
            if let Some(start) = stack.iter().position(|entry| *entry == current) {
                let path = stack[start..]
                    .iter()
                    .chain(std::iter::once(&current))
                    .map(|(address, channel)| self.label(address, *channel))
                    .collect::<Vec<_>>()
                    .join(" -> ");

                return Err(format!("Track dependency cycle: {path}."));
            }
            stack.push(current);
        }

        let result = self
            .runtime
            .ok_or_else(|| "Track expression runtime is unavailable.".to_owned())
            .and_then(|runtime| {
                runtime.track_expression(expression, &|address, channel| {
                    if let Some(before_read) = self.before_read {
                        before_read(address, channel)?;
                    }
                    self.sample(address, channel, time)
                })
            });
        self.stack.borrow_mut().pop();
        if let Ok(value) = &result {
            self.evaluated.borrow_mut().insert(key, value.clone());
        }

        result
    }

    fn label(&self, address: &TrackAddress, channel: u8) -> String {
        let name = self.world.get::<&Name>(address.entity).ok();
        let owner = name.as_ref().map_or_else(
            || format!("{:?}", address.entity),
            |name| name.get().to_owned(),
        );
        let field = address.storage.name();
        let value = address.storage.get(self.world, address.entity);
        let suffix = match value {
            TrackValue::Vector2(_) | TrackValue::Vector3(_) => {
                ["x", "y", "z"].get(channel as usize)
            }
            TrackValue::Color(_) | TrackValue::Paint(_) => {
                ["r", "g", "b", "a", "gradient"].get(channel as usize)
            }
            TrackValue::Quad(_) => ["a", "b", "c", "d"].get(channel as usize),
            _ => None,
        };

        suffix.map_or_else(
            || format!("{owner}.{field}"),
            |suffix| format!("{owner}.{field}.{suffix}"),
        )
    }
}
