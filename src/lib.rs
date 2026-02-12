// Copyright (c) Microsoft Corporation.
// Licensed under the MIT license.

#![feature(test)]
#![feature(allocator_api)]

mod future;
mod handle;
mod page;
mod pin_slab;
mod result;
pub mod scheduler;
mod waker64;

//==============================================================================
// Exports
//==============================================================================

pub use self::{
    future::SchedulerFuture,
    handle::SchedulerHandle,
    result::FutureResult,
    scheduler::Scheduler,
};
